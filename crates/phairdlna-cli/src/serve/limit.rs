//! The bounds of the connections.
//!
//! What: the number of connections the server opens at the same time, and the
//!       deadline every read and every write carries.
//! Why: a server that accepts every connection and waits for ever on a
//!       client that never speaks is a server that one host on the network can
//!       take down (`SEC-012`, `SEC-016`). The bounds are here, not in the
//!       core, because they are properties of the socket (`ADR-0001`).
//! Example: a client that opens a connection and says nothing is cut off when
//!       the read deadline passes; a connection beyond the bound is closed at
//!       once, and the open ones go on.

use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, Sleep};

/// The pause between two attempts to accept a connection.
///
/// The pause keeps a socket that is broken from spinning the daemon.
const ACCEPT_PAUSE: Duration = Duration::from_millis(50);
const MAX_CONNECTIONS_PER_SOURCE: usize = 4;

/// The number of connections that may be open at the same time.
///
/// The count is the number of connections the server is holding, not the
/// number of clients it has seen: a connection that ends gives its place
/// back.
#[derive(Debug, Clone)]
pub struct ConnectionBudget {
    /// The number of open connections.
    open: Arc<AtomicUsize>,
    /// The number of connections that may be open.
    limit: usize,
}

impl ConnectionBudget {
    /// A budget that allows the given number of connections.
    pub fn new(limit: usize) -> Self {
        Self {
            open: Arc::new(AtomicUsize::new(0)),
            limit,
        }
    }

    /// Whether a new connection may be opened.
    ///
    /// The check and the count happen together, so that two connections that
    /// arrive at the same moment cannot both slip past the bound.
    pub fn admits(&self) -> bool {
        let mut current = self.open.load(Ordering::SeqCst);
        loop {
            if current >= self.limit {
                return false;
            }
            match self.open.compare_exchange_weak(
                current,
                current + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => return true,
                Err(actual) => current = actual,
            }
        }
    }

    /// The number of connections that are open.
    pub fn open(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }

    /// Gives the place of a connection back.
    pub fn release(&self) {
        self.open.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The listener of the server: it accepts connections, and it keeps them
/// inside the bounds.
pub struct CappedListener {
    /// The socket that listens.
    listener: TcpListener,
    /// The number of connections that may be open.
    budget: ConnectionBudget,
    source_counts: Arc<Mutex<HashMap<std::net::IpAddr, usize>>>,
    /// How long a connection may stay idle.
    read_timeout: Duration,
    /// How long the server may take to write an answer.
    write_timeout: Duration,
}

impl CappedListener {
    /// Builds a listener that keeps the connections inside the bounds.
    pub fn new(
        listener: TcpListener,
        limit: usize,
        read_timeout: Duration,
        write_timeout: Duration,
    ) -> Self {
        Self {
            listener,
            budget: ConnectionBudget::new(limit.max(1)),
            source_counts: Arc::new(Mutex::new(HashMap::new())),
            read_timeout,
            write_timeout,
        }
    }

    /// The number of connections that are open.
    pub fn open_connections(&self) -> usize {
        self.budget.open()
    }
}

impl axum::serve::Listener for CappedListener {
    /// The connection the server reads and writes.
    type Io = DeadlineIo;
    /// The address of the peer.
    type Addr = SocketAddr;

    /// Accepts a connection, if the bound allows it.
    ///
    /// A connection beyond the bound is closed at once: the client sees a
    /// connection that ends before a word was written, and the connections
    /// that are open go on (`SEC-012`).
    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            let (stream, address) = match self.listener.accept().await {
                Ok(pair) => pair,
                Err(_) => {
                    tokio::time::sleep(ACCEPT_PAUSE).await;
                    continue;
                }
            };
            if !self.budget.admits() {
                continue;
            }
            let source = address.ip();
            if !admit_source(&self.source_counts, source) {
                self.budget.release();
                continue;
            }
            let connection = DeadlineIo::new(
                stream,
                self.read_timeout,
                self.write_timeout,
                Duration::from_secs(30),
                self.budget.clone(),
                source,
                Arc::clone(&self.source_counts),
            );
            return (connection, address);
        }
    }

    /// The address the server listens on.
    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}

/// The address of the client that sent a request.
///
/// The address comes from the socket and not from a header: a header is
/// written by the client, and a client that is not allowed may write whatever
/// it likes (`CFG-009`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerAddress(pub SocketAddr);

impl axum::extract::connect_info::Connected<axum::serve::IncomingStream<'_, CappedListener>>
    for PeerAddress
{
    /// The address of the peer of the connection.
    fn connect_info(stream: axum::serve::IncomingStream<'_, CappedListener>) -> Self {
        PeerAddress(*stream.remote_addr())
    }
}

/// A connection with a deadline on every read and every write.
///
/// The deadline is a deadline of *silence*: it is set again after every piece
/// that was read or written. A client that speaks slowly is served; a client
/// that stops speaking is cut off (`SEC-016`).
pub struct DeadlineIo {
    /// The socket.
    stream: TcpStream,
    /// When the next read must have happened.
    read_deadline: Pin<Box<Sleep>>,
    /// Absolute deadline from accept; unlike the silence deadline it never resets.
    request_deadline: Pin<Box<Sleep>>,
    /// When the next write must have happened.
    write_deadline: Pin<Box<Sleep>>,
    /// How long a connection may stay idle.
    read_timeout: Duration,
    /// How long the server may take to write an answer.
    write_timeout: Duration,
    /// The place of this connection in the budget.
    budget: ConnectionBudget,
    source: std::net::IpAddr,
    source_counts: Arc<Mutex<HashMap<std::net::IpAddr, usize>>>,
}

impl DeadlineIo {
    /// Builds a connection that carries the deadlines.
    fn new(
        stream: TcpStream,
        read_timeout: Duration,
        write_timeout: Duration,
        request_timeout: Duration,
        budget: ConnectionBudget,
        source: std::net::IpAddr,
        source_counts: Arc<Mutex<HashMap<std::net::IpAddr, usize>>>,
    ) -> Self {
        Self {
            stream,
            read_deadline: Box::pin(tokio::time::sleep(read_timeout)),
            request_deadline: Box::pin(tokio::time::sleep(request_timeout)),
            write_deadline: Box::pin(tokio::time::sleep(write_timeout)),
            read_timeout,
            write_timeout,
            budget,
            source,
            source_counts,
        }
    }
}

impl Drop for DeadlineIo {
    /// Gives the place of the connection back.
    fn drop(&mut self) {
        self.budget.release();
        release_source(&self.source_counts, self.source);
    }
}

impl AsyncRead for DeadlineIo {
    /// Reads the next piece of the connection.
    fn poll_read(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if request_deadline_expired(&mut this.request_deadline, context) {
            return Poll::Ready(Err(timed_out("the whole request timed out")));
        }
        let stream = Pin::new(&mut this.stream);
        match stream.poll_read(context, buffer) {
            Poll::Ready(result) => {
                this.read_deadline
                    .as_mut()
                    .reset(Instant::now() + this.read_timeout);
                Poll::Ready(result)
            }
            Poll::Pending => match this.read_deadline.as_mut().poll(context) {
                Poll::Ready(_) => Poll::Ready(Err(timed_out("the connection timed out"))),
                Poll::Pending => Poll::Pending,
            },
        }
    }
}

/// Whether the absolute request timer has elapsed.
fn request_deadline_expired(deadline: &mut Pin<Box<Sleep>>, context: &mut Context<'_>) -> bool {
    deadline.as_mut().poll(context).is_ready()
}

/// Admits a source while it remains under its connection cap.
fn admit_source(
    counts: &Arc<Mutex<HashMap<std::net::IpAddr, usize>>>,
    source: std::net::IpAddr,
) -> bool {
    let mut counts = counts.lock().unwrap_or_else(|error| error.into_inner());
    let count = counts.entry(source).or_default();
    if *count >= MAX_CONNECTIONS_PER_SOURCE {
        return false;
    }
    *count += 1;
    true
}

/// Releases one source's connection slot and forgets an idle source.
fn release_source(counts: &Arc<Mutex<HashMap<std::net::IpAddr, usize>>>, source: std::net::IpAddr) {
    let mut counts = counts.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(count) = counts.get_mut(&source) {
        *count = count.saturating_sub(1);
        if *count == 0 {
            counts.remove(&source);
        }
    }
}

impl AsyncWrite for DeadlineIo {
    /// Writes the next piece of the answer.
    fn poll_write(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let stream = Pin::new(&mut this.stream);
        match stream.poll_write(context, buffer) {
            Poll::Ready(result) => {
                this.write_deadline
                    .as_mut()
                    .reset(Instant::now() + this.write_timeout);
                Poll::Ready(result)
            }
            Poll::Pending => match this.write_deadline.as_mut().poll(context) {
                Poll::Ready(_) => Poll::Ready(Err(timed_out("the answer timed out"))),
                Poll::Pending => Poll::Pending,
            },
        }
    }

    /// Flushes the answer.
    fn poll_flush(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        Pin::new(&mut this.stream).poll_flush(context)
    }

    /// Closes the answer.
    fn poll_shutdown(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        Pin::new(&mut this.stream).poll_shutdown(context)
    }
}

/// The error of a connection that ran out of time.
fn timed_out(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, message)
}

#[cfg(test)]
#[path = "limit/tests.rs"]
mod tests;
