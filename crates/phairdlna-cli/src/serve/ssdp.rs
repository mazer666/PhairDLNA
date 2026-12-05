//! The discovery socket of the daemon.
//!
//! What: the multicast socket that advertises the server and answers the
//!       searches of the clients.
//! Why: a client finds a DLNA server by asking the network for it. The socket
//!       is the only place where the server is *seen*; everything else it
//!       serves (`F-01`, `INT-001` … `INT-019`).
//! Example: the socket sends `NOTIFY * HTTP/1.1` with `NTS: ssdp:alive` every
//!       few minutes and answers an `M-SEARCH` with a unicast `HTTP/1.1 200 OK`.
//!
//! **The rules of the socket.**
//!
//! - It sends **only** the advertisements and the answers (`SEC-091`).
//! - It answers a search **only** for the targets the server advertises, and
//!   the answer goes back to the address the search came from (`INT-010`).
//! - A datagram it cannot read is **ignored**, not an error: the socket is on
//!   an untrusted network.
//! - It never blocks the server: the discovery runs beside the media delivery,
//!   never in front of it.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use phairdlna_core::ssdp::{
    advertised_targets, build_advertisement, build_response, location_url, matching_targets,
    parse_search, reply_delay_millis, DeviceIdentity, DiscoveryRateLimiter, ServerIdentity, Target,
    ADVERTISEMENT_INTERVAL_SECONDS, MULTICAST_GROUP, MULTICAST_TTL,
};
use tokio::net::UdpSocket;

use super::log::Logger;

/// The number of advertisements the server sends when it starts.
///
/// The specification asks for an advertisement when the server comes up; many
/// clients listen a little later, so the first advertisements are repeated.
const START_ADVERTISEMENTS: usize = 3;

/// The time between two advertisements.
const START_ADVERTISEMENT_GAP: Duration = Duration::from_millis(500);

/// Interval for checking system sleep/wake drift and multicast health.
const HEALTH_CHECK_INTERVAL: Duration = Duration::from_secs(30);

/// Wall-clock vs monotonic-clock drift threshold indicating system sleep.
const SLEEP_DRIFT_THRESHOLD: Duration = Duration::from_secs(15);

/// The discovery socket of the server.
pub struct SsdpSocket {
    socket: Arc<UdpSocket>,
    host: Ipv4Addr,
    advertise_port: u16,
    /// The number of answers that may wait at the same time.
    answers: Arc<tokio::sync::Semaphore>,
    rate_limiter: Arc<Mutex<DiscoveryRateLimiter>>,
    rate_limited: Arc<AtomicU64>,
    identity: DeviceIdentity,
    targets: Vec<Target>,
    server: ServerIdentity,
    location: String,
    pub(super) logger: Logger,
}

impl SsdpSocket {
    /// Binds the socket and joins the multicast group.
    ///
    /// The socket binds the SSDP port on every address of the machine and joins
    /// the group, so that the advertisements of the server reach the clients on
    /// the local network (`INT-004`).
    pub async fn bind(
        identity: &DeviceIdentity,
        server: ServerIdentity,
        host: Ipv4Addr,
        port: u16,
        multicast_port: u16,
        advertise_port: u16,
        logger: Logger,
    ) -> Result<Self, String> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, multicast_port))
            .await
            .map_err(|error| format!("the SSDP port {multicast_port} cannot be opened: {error}"))?;
        socket
            .join_multicast_v4(MULTICAST_GROUP, Ipv4Addr::UNSPECIFIED)
            .map_err(|error| format!("the multicast group cannot be joined: {error}"))?;
        if !host.is_unspecified() {
            let _ = socket.join_multicast_v4(MULTICAST_GROUP, host);
        }
        // The advertisements must not leave the local link (`INT-016`).
        socket
            .set_multicast_ttl_v4(u32::from(MULTICAST_TTL))
            .map_err(|error| format!("the multicast time to live cannot be set: {error}"))?;
        let ssdp = Self {
            socket: Arc::new(socket),
            host,
            advertise_port,
            answers: Arc::new(tokio::sync::Semaphore::new(MAX_WAITING_ANSWERS)),
            rate_limiter: Arc::new(Mutex::new(DiscoveryRateLimiter::new())),
            rate_limited: Arc::new(AtomicU64::new(0)),
            identity: identity.clone(),
            targets: advertised_targets(identity),
            server,
            location: location_url(&host.to_string(), port),
            logger,
        };
        Ok(ssdp)
    }

    /// Renews IGMP multicast group membership on both the default interface and `self.host`.
    ///
    /// Why: sleep/wake cycles or IGMP querier timeouts can drop multicast
    /// membership without closing the UDP socket.
    fn refresh_multicast(&self) {
        let _ = self
            .socket
            .leave_multicast_v4(MULTICAST_GROUP, Ipv4Addr::UNSPECIFIED);
        let _ = self
            .socket
            .join_multicast_v4(MULTICAST_GROUP, Ipv4Addr::UNSPECIFIED);
        if !self.host.is_unspecified() {
            let _ = self.socket.leave_multicast_v4(MULTICAST_GROUP, self.host);
            let _ = self.socket.join_multicast_v4(MULTICAST_GROUP, self.host);
        }
    }

    /// The targets the server advertises.
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }

    /// The number of SSDP searches dropped by the per-source rate limit.
    pub fn rate_limited_searches(&self) -> u64 {
        self.rate_limited.load(Ordering::Relaxed)
    }

    /// Sends the advertisements that say the server is here.
    ///
    /// The start sends the advertisement a few times in a row, so that a client
    /// that just joined the group hears it; every later cycle sends it once
    /// (`INT-004`).
    pub async fn advertise_alive(&self) -> Result<(), String> {
        self.advertise_rounds(START_ADVERTISEMENTS).await
    }

    /// Sends the advertisement of every target a number of times.
    async fn advertise_rounds(&self, rounds: usize) -> Result<(), String> {
        for round in 0..rounds {
            for target in &self.targets {
                self.send(build_advertisement(
                    target,
                    &self.server,
                    &self.location,
                    true,
                ))
                .await?;
            }
            if round + 1 < rounds {
                tokio::time::sleep(START_ADVERTISEMENT_GAP).await;
            }
        }
        self.logger.info(
            "advertising",
            &[("targets", &self.targets.len().to_string())],
        );
        Ok(())
    }

    /// Sends the advertisements that say the server is gone.
    pub async fn advertise_byebye(&self) -> Result<(), String> {
        for target in &self.targets {
            self.send(build_advertisement(
                target,
                &self.server,
                &self.location,
                false,
            ))
            .await?;
        }
        self.logger.info("the advertisements are withdrawn", &[]);
        Ok(())
    }

    /// Runs the discovery until the socket is closed.
    ///
    /// Four things happen concurrently: the server advertises itself on start
    /// and every `max-age/4` seconds (`INT-004`), checks every 30s for system
    /// sleep/wake drift, answers searches (`INT-001`), and stops on shutdown
    /// (`OPS-008`).
    pub async fn run(&self, mut shutdown: tokio::sync::watch::Receiver<bool>) {
        if let Err(error) = self.advertise_alive().await {
            self.logger
                .warn("the advertisement could not be sent", &[("reason", &error)]);
        }
        let mut ticker = tokio::time::interval(advertisement_interval());
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        ticker.tick().await;
        let health_interval = HEALTH_CHECK_INTERVAL.min(advertisement_interval().min(Duration::from_secs(120)));
        let mut health_ticker = tokio::time::interval(health_interval);
        health_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        health_ticker.tick().await;
        let (mut last_wall, mut last_mono) = (SystemTime::now(), Instant::now());
        let mut buffer = vec![0u8; 2048];
        loop {
            tokio::select! {
                received = self.socket.recv_from(&mut buffer) => {
                    match received {
                        Ok((read, from)) => self.answer_in_background(&buffer[..read], from),
                        Err(error) => self.logger.warn("a datagram could not be read", &[("reason", &error.to_string())]),
                    }
                }
                _ = ticker.tick() => {
                    // Refresh IGMP membership before each periodic advertisement.
                    self.refresh_multicast();
                    if let Err(error) = self.advertise_rounds(1).await {
                        self.logger.warn("the advertisement could not be sent", &[("reason", &error)]);
                    }
                }
                _ = health_ticker.tick() => self.handle_health_tick(&mut last_wall, &mut last_mono).await,
                _ = shutdown.changed() => return,
            }
        }
    }

    /// Checks whether the host slept since the previous tick; on wake, refreshes
    /// multicast membership and immediately re-advertises `ssdp:alive`.
    async fn handle_health_tick(&self, last_wall: &mut SystemTime, last_mono: &mut Instant) {
        let now_wall = SystemTime::now();
        let now_mono = Instant::now();
        let woke = is_sleep_wake_drift(*last_wall, now_wall, *last_mono, now_mono);
        *last_wall = now_wall;
        *last_mono = now_mono;
        if !woke {
            return;
        }
        self.refresh_multicast();
        if let Err(error) = self.advertise_alive().await {
            self.logger
                .warn("the advertisement could not be sent", &[("reason", &error)]);
        } else {
            self.logger.info("ssdp refreshed after sleep/wake", &[]);
        }
    }

    /// Answers one datagram in a task of its own.
    ///
    /// The answer is delayed by up to `MX` seconds (`INT-008`); a waiting
    /// answer must not hold up the searches that arrive in the meantime.
    ///
    /// The number of waiting answers is bounded: a host that floods the group
    /// with searches must not make the server open an endless number of tasks
    /// (`PROJECT-STANDARDS.md` §2.4). A search that arrives when the bound is
    /// reached is dropped.
    fn answer_in_background(&self, datagram: &[u8], from: SocketAddr) {
        let text = String::from_utf8_lossy(datagram).into_owned();
        let Ok(search) = parse_search(&text) else {
            return;
        };
        let permitted = self
            .rate_limiter
            .lock()
            .map(|mut limiter| limiter.check_and_record(from.ip(), std::time::Instant::now()))
            .unwrap_or(false);
        if !permitted {
            self.rate_limited.fetch_add(1, Ordering::Relaxed);
            self.logger.warn(
                "an SSDP search was rate limited",
                &[("source", &from.ip().to_string())],
            );
            return;
        }
        let Ok(permit) = Arc::clone(&self.answers).try_acquire_owned() else {
            self.logger.warn(
                "a search was dropped: too many answers are waiting",
                &[("bound", &MAX_WAITING_ANSWERS.to_string())],
            );
            return;
        };
        let identity = self.identity.clone();
        let server = self.server.clone();
        let location = self.location.clone();
        let logger = self.logger.clone();
        let socket = Arc::clone(&self.socket);
        tokio::spawn(async move {
            let _permit = permit;
            let matching = matching_targets(&identity, &search.search_target);
            if matching.is_empty() {
                return;
            }
            let delay = reply_delay_millis(search.mx, jitter());
            tokio::time::sleep(Duration::from_millis(delay)).await;
            for target in matching {
                let answer = build_response(&target, &server, &location);
                Self::send_one_answer(&socket, &answer, from, &logger).await;
            }
        });
    }

    /// Sends a single unicast SSDP search reply.
    async fn send_one_answer(
        socket: &tokio::net::UdpSocket,
        answer: &str,
        to: SocketAddr,
        logger: &Logger,
    ) {
        if let Err(error) = socket.send_to(answer.as_bytes(), to).await {
            logger.warn(
                "an answer could not be sent",
                &[("reason", &error.to_string())],
            );
        }
    }

    /// Sends a datagram to the multicast group.
    ///
    /// The advertisements go to the port the specification names, which is the
    /// port the socket listens on. A test may name another one, so that it can
    /// listen for the advertisements without competing with the server for the
    /// port (`INT-004`).
    async fn send(&self, message: impl AsRef<str>) -> Result<(), String> {
        self.send_to(message, multicast_address(self.advertise_port))
            .await
    }

    /// Sends a datagram to one address.
    async fn send_to(&self, message: impl AsRef<str>, to: SocketAddr) -> Result<(), String> {
        self.socket
            .send_to(message.as_ref().as_bytes(), to)
            .await
            .map(|_| ())
            .map_err(|error| format!("the datagram could not be sent: {error}"))
    }
}

/// The address of the multicast group.
///
/// The port is the one the socket listens on: the specification names 1900, and
/// a test may name another one to stay out of the way of the network.
fn multicast_address(port: u16) -> SocketAddr {
    SocketAddr::new(MULTICAST_GROUP.into(), port)
}

/// A small random number, in milliseconds.
///
/// The answer to a search may be delayed by any moment up to the `MX` of the
/// search, so that two servers do not answer at the same time (`INT-012`).
fn jitter() -> u64 {
    // The value comes from the hash of a random seed, not from the clock: two
    // servers that answer at the same moment must not answer at the same
    // millisecond.
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u32(std::process::id());
    hasher.finish() % 250
}

/// The number of answers that may wait at the same time.
///
/// The bound keeps a flood of searches from opening an endless number of
/// tasks; a search that arrives when the bound is reached is dropped
/// (`PROJECT-STANDARDS.md` §2.4).
const MAX_WAITING_ANSWERS: usize = 32;

/// The time between two advertisements.
pub fn advertisement_interval() -> Duration {
    Duration::from_secs(u64::from(ADVERTISEMENT_INTERVAL_SECONDS))
}

/// Returns `true` when wall-clock time advanced more than monotonic time by
/// `SLEEP_DRIFT_THRESHOLD`, indicating the host slept and woke up.
fn is_sleep_wake_drift(
    last_wall: SystemTime,
    now_wall: SystemTime,
    last_mono: Instant,
    now_mono: Instant,
) -> bool {
    let wall_elapsed = now_wall.duration_since(last_wall).unwrap_or(Duration::ZERO);
    let mono_elapsed = now_mono.saturating_duration_since(last_mono);
    wall_elapsed > mono_elapsed.saturating_add(SLEEP_DRIFT_THRESHOLD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_wake_drift_detects_sleep_and_ignores_normal_or_backward_clocks() {
        let base_wall = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let base_mono = Instant::now();
        let cases = [(30_i64, 30_u64, false), (45, 30, false), (46, 30, true), (-60, 30, false)];
        for (wall_delta, mono_secs, expected) in cases {
            let now_wall = if wall_delta >= 0 {
                base_wall + Duration::from_secs(wall_delta as u64)
            } else {
                base_wall - Duration::from_secs(wall_delta.unsigned_abs())
            };
            assert_eq!(is_sleep_wake_drift(base_wall, now_wall, base_mono, base_mono + Duration::from_secs(mono_secs)), expected);
        }
    }
}
