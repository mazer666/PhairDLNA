//! Live external audio remux delivery.
//!
//! What: starts a configured transcoder and forwards its stdout to one client.
//! Why: an abandoned HTTP body must close its channel and kill its child.
//! Example: the media route calls [`start`] for an explicit audio-remux request.

use std::path::Path;
use std::pin::Pin;
use std::process::Stdio;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::body::{Body, Bytes};
use futures_core::Stream;
use phairdlna_core::config::TranscodeSection;
use phairdlna_core::transcode::{build_audio_remux_args, resolve_ffmpeg_command};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::mpsc;

use super::resources::StreamToken;
use super::transfers::TransferHandle;
use tokio::sync::OwnedSemaphorePermit;

/// Starts a direct-argv child and returns a body that owns the transfer guards.
pub(super) async fn start(
    path: &Path,
    settings: &TranscodeSection,
    start_seconds: Option<f64>,
    transfer: TransferHandle,
    permit: OwnedSemaphorePermit,
    process_permit: OwnedSemaphorePermit,
    token: StreamToken,
) -> Result<Body, String> {
    if !settings.enabled {
        return Err("transcoding is disabled".to_owned());
    }
    let command = resolve_ffmpeg_command(settings.command.as_deref())
        .ok_or("no transcoder command is configured or bundled")?;
    let args = build_audio_remux_args(
        path,
        start_seconds,
        settings.target_audio_codec.as_deref().unwrap_or("ac3"),
    );
    let mut child = Command::new(command)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("could not start transcoder: {error}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or("transcoder stdout is unavailable")?;
    let (sender, receiver) = mpsc::channel(16);
    let timeout = Duration::from_secs(settings.max_process_duration_seconds);
    tokio::spawn(async move {
        let _guards = (transfer, permit, process_permit, token);
        run_child(&mut child, &mut stdout, sender, timeout).await;
    });
    Ok(Body::from_stream(ChannelStream { receiver }))
}

/// Enforces a timeout around stdout forwarding and reports process errors.
async fn run_child(
    child: &mut tokio::process::Child,
    stdout: &mut tokio::process::ChildStdout,
    sender: mpsc::Sender<Result<Bytes, std::io::Error>>,
    timeout: Duration,
) {
    match tokio::time::timeout(timeout, forward_child(child, stdout, &sender)).await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            let _ = sender.send(Err(error)).await;
        }
        Err(_) => {
            child.kill().await.ok();
            let _ = sender.send(Err(timeout_error())).await;
        }
    }
}

/// Copies stdout in bounded chunks and kills the process when its receiver closes.
async fn forward_child(
    child: &mut tokio::process::Child,
    stdout: &mut tokio::process::ChildStdout,
    sender: &mpsc::Sender<Result<Bytes, std::io::Error>>,
) -> Result<(), std::io::Error> {
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = stdout.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        if sender
            .send(Ok(Bytes::copy_from_slice(&buffer[..read])))
            .await
            .is_err()
        {
            child.kill().await.ok();
            return Ok(());
        }
    }
    let status = child.wait().await?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other("transcoder exited unsuccessfully"))
    }
}

/// Creates the error sent when the configured wall-clock limit expires.
fn timeout_error() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::TimedOut, "transcoder timed out")
}

/// Adapts the bounded Tokio channel to the HTTP body stream.
struct ChannelStream {
    receiver: mpsc::Receiver<Result<Bytes, std::io::Error>>,
}

impl Stream for ChannelStream {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.receiver.poll_recv(context)
    }
}
