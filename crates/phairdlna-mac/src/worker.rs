//! The thread that talks to the administration surface.
//!
//! What: the thread that owns the client, the commands it takes and the
//!       answers it gives.
//! Why: the main thread of a menu bar application belongs to the drawing and
//!      must never wait for the network; a request that blocks the event loop
//!      makes the menu stutter and freezes the whole system (`MB-002`).
//! Example: the application asks the worker for the state of the server and
//!          takes the answer when the timer of the menu bar ticks.
//!
//! **One request at a time.** The worker takes one command at a time and the
//! channel of the commands holds one command, so that the application never
//! has more than one request in flight.
//!
//! **The worker owns the client.** The client of the administration surface
//! lives in the worker and not in the application, because the client opens a
//! socket and a socket belongs to the thread that waits for it.

use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender, TryRecvError, TrySendError};
use std::thread::JoinHandle;

use crate::ipc::client::{AdminClient, ClientError};
use crate::ipc::http::Transport;
use crate::ipc::snapshots::{RescanReport, StatusSnapshot, TransferSnapshot};
use crate::model::{RootInfo, ServerSnapshot, ServerState, TransferInfo};

/// What the application asks the worker to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Read the state of the server again.
    Refresh,
    /// Read the library again.
    Rescan,
    /// Ask the server to cancel its active library scan.
    CancelRescan,
    /// Fetch the full diagnostics JSON report.
    ExportDiagnostics,
}

/// What the worker answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The state of the server.
    State(Box<ServerSnapshot>),
    /// What the scan of the library found.
    Scanned(RescanReport),
    /// Whether the server accepted the cancellation request.
    CancelRequested(bool),
    /// The raw diagnostics JSON report.
    Diagnostics(String),
    /// The surface could not be reached.
    Failed(ClientError),
}

/// Why the worker could not be started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerError {
    /// What the system said.
    pub reason: String,
}

/// The background workers that talk to the administration surface without blocking each other.
#[derive(Debug)]
pub struct Worker {
    /// Coalesced channel for periodic/immediate status refreshes.
    refresh_tx: Option<SyncSender<()>>,
    /// Channel for long-running actions (rescan, diagnostics export).
    action_tx: Option<Sender<Command>>,
    /// Dedicated non-blocking channel for scan cancellation.
    cancel_tx: Option<SyncSender<()>>,
    /// The answers from the workers.
    answers: Option<Receiver<Answer>>,
    /// The worker threads, joined on drop.
    threads: Vec<JoinHandle<()>>,
}

impl Worker {
    /// Starts the workers and asks for the initial state of the server.
    ///
    /// Status polling, long-running scans, and scan cancellation run on
    /// separate threads so a running scan never blocks status updates or
    /// `CancelRescan` (`MB-002`).
    pub fn spawn<T: Transport + Clone + Send + 'static>(
        client: AdminClient<T>,
    ) -> Result<Self, WorkerError> {
        let (refresh_tx, refresh_rx) = sync_channel(1);
        let (action_tx, action_rx) = channel();
        let (cancel_tx, cancel_rx) = sync_channel(1);
        let (answers_out, answers) = channel();
        refresh_tx.send(()).map_err(|error| WorkerError {
            reason: error.to_string(),
        })?;
        let mut status_client = client.clone();
        let status_answers = answers_out.clone();
        let status_thread = spawn_worker("phairdlna-admin-status", move || {
            while refresh_rx.recv().is_ok() {
                let answer = answer_of(&mut status_client, Command::Refresh);
                if status_answers.send(answer).is_err() {
                    break;
                }
            }
        })?;
        let mut action_client = client.clone();
        let action_answers = answers_out.clone();
        let action_thread = spawn_worker("phairdlna-admin-action", move || {
            while let Ok(command) = action_rx.recv() {
                let answer = answer_of(&mut action_client, command);
                if action_answers.send(answer).is_err() {
                    break;
                }
            }
        })?;
        let mut cancel_client = client;
        let cancel_thread = spawn_worker("phairdlna-admin-cancel", move || {
            while cancel_rx.recv().is_ok() {
                let answer = answer_of(&mut cancel_client, Command::CancelRescan);
                if answers_out.send(answer).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self {
            refresh_tx: Some(refresh_tx),
            action_tx: Some(action_tx),
            cancel_tx: Some(cancel_tx),
            answers: Some(answers),
            threads: vec![status_thread, action_thread, cancel_thread],
        })
    }

    /// Asks the appropriate worker lane for something.
    ///
    /// `Refresh` and `CancelRescan` coalesce duplicates; `Rescan` and
    /// `ExportDiagnostics` never block on `Refresh`.
    pub fn ask(&self, command: Command) -> bool {
        match command {
            Command::Refresh => {
                let Some(tx) = &self.refresh_tx else {
                    return false;
                };
                !matches!(
                    tx.try_send(()),
                    Err(TrySendError::Full(_) | TrySendError::Disconnected(_))
                )
            }
            Command::CancelRescan => {
                let Some(tx) = &self.cancel_tx else {
                    return false;
                };
                !matches!(
                    tx.try_send(()),
                    Err(TrySendError::Full(_) | TrySendError::Disconnected(_))
                )
            }
            Command::Rescan | Command::ExportDiagnostics => {
                let Some(tx) = &self.action_tx else {
                    return false;
                };
                tx.send(command).is_ok()
            }
        }
    }

    /// Takes an answer of the worker, if there is one.
    pub fn take(&self) -> Option<Answer> {
        let answers = self.answers.as_ref()?;
        match answers.try_recv() {
            Ok(answer) => Some(answer),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}

impl Drop for Worker {
    /// Stops all worker threads when the worker is dropped.
    fn drop(&mut self) {
        self.refresh_tx = None;
        self.action_tx = None;
        self.cancel_tx = None;
        self.answers = None;
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

fn spawn_worker(
    name: &str,
    f: impl FnOnce() + Send + 'static,
) -> Result<JoinHandle<()>, WorkerError> {
    std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(f)
        .map_err(|error| WorkerError {
            reason: error.to_string(),
        })
}

/// The answer of one command.
fn answer_of<T: Transport>(client: &mut AdminClient<T>, command: Command) -> Answer {
    match command {
        Command::Refresh => match client.status() {
            Ok(status) => Answer::State(Box::new(state_of(&status, client))),
            Err(error) => Answer::Failed(error),
        },
        Command::Rescan => match client.rescan() {
            Ok(report) => Answer::Scanned(report),
            Err(error) => Answer::Failed(error),
        },
        Command::CancelRescan => match client.cancel_rescan() {
            Ok(cancelled) => Answer::CancelRequested(cancelled),
            Err(error) => Answer::Failed(error),
        },
        Command::ExportDiagnostics => match client.raw_diagnostics() {
            Ok(json) => Answer::Diagnostics(json),
            Err(error) => Answer::Failed(error),
        },
    }
}

/// The state of the server, out of the answer of the surface.
fn state_of<T: Transport>(status: &StatusSnapshot, client: &mut AdminClient<T>) -> ServerSnapshot {
    let mut snapshot = ServerSnapshot {
        state: if status.scanning {
            ServerState::Scanning
        } else {
            lifecycle_state(status.lifecycle_state.as_deref())
        },
        device_name: status.device_name.clone(),
        device_address: status.device_address.clone(),
        discovery_available: status.discovery_available,
        uptime_seconds: status.uptime_seconds,
        active_streams: status.active_streams,
        catalogue_objects: status.catalogue_objects,
        roots: status.roots.iter().map(root_of).collect(),
        effective_interface: status.effective_interface.clone(),
        effective_address: status.effective_address.clone(),
        listener_state: status.listener_state.clone(),
        last_recovery_event: status.last_recovery_event.clone(),
        scan_progress: status.scanning.then(|| crate::model::ScanProgressInfo {
            current_folder: None,
            processed_items: (status.scanned_objects > 0).then_some(status.scanned_objects),
            phase: Some("scanning".to_owned()),
        }),
        ..ServerSnapshot::default()
    };
    if let Ok(diagnostics) = client.diagnostics() {
        snapshot.warnings = diagnostics.warnings;
        snapshot.transfers = diagnostics.transfers.iter().map(transfer_of).collect();
        snapshot.last_scan = diagnostics.last_scan;
    }
    snapshot
}

fn lifecycle_state(state: Option<&str>) -> ServerState {
    match state {
        Some("starting") => ServerState::Starting,
        Some("degraded") => ServerState::Degraded,
        Some("stopped") | Some("failed") => ServerState::Stopped,
        _ => ServerState::Running,
    }
}

/// One root of the library, as the menu shows it.
fn root_of(root: &crate::ipc::snapshots::RootSnapshot) -> RootInfo {
    RootInfo {
        name: root.name.clone(),
        mounted: root.mounted,
        objects: root.objects,
    }
}

/// One stream, as the menu shows it.
fn transfer_of(transfer: &TransferSnapshot) -> TransferInfo {
    TransferInfo {
        client: transfer.client.clone(),
        title: transfer.title.clone(),
    }
}
