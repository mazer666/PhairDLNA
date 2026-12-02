//! Runs an explicitly configured transcoder as an isolated child process.
//!
//! What: starts a configured executable with a discrete argument list and
//!      enforces a wall-clock limit and cancellation.
//! Why: a user-installed media tool must not be interpreted by a shell or left
//!      running after its transfer is abandoned.
//! Example: construct [`TranscodeRunner`] from `Config::transcode`, call
//!      [`TranscodeRunner::spawn`] with `&["-i", input]`, then [`TranscodeChild::wait`].

use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::config::TranscodeSection;

/// A clear reason that a requested transcode could not be run.
#[derive(Debug)]
pub enum TranscodeError {
    /// Transcoding was not explicitly enabled.
    Disabled,
    /// Transcoding was enabled but no executable path was configured.
    MissingCommand,
    /// The configured executable could not be started.
    Spawn(std::io::Error),
    /// The child exceeded its configured wall-clock duration and was killed.
    TimedOut,
    /// The caller cancelled the job and the child was killed.
    Cancelled,
    /// The child exited unsuccessfully.
    Failed(ExitStatus),
    /// Waiting for or terminating the child failed.
    Process(std::io::Error),
}

impl std::fmt::Display for TranscodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Disabled => {
                formatter.write_str("transcoding is disabled; direct play is retained")
            }
            Self::MissingCommand => formatter.write_str(
                "transcoding is enabled but no command is configured; file is incompatible",
            ),
            Self::Spawn(error) => write!(
                formatter,
                "could not start the configured transcoder: {error}"
            ),
            Self::TimedOut => {
                formatter.write_str("transcoder exceeded its time limit and was terminated")
            }
            Self::Cancelled => {
                formatter.write_str("transcode was cancelled and its child was terminated")
            }
            Self::Failed(status) => write!(formatter, "transcoder exited unsuccessfully: {status}"),
            Self::Process(error) => write!(
                formatter,
                "could not manage the transcoder process: {error}"
            ),
        }
    }
}

impl std::error::Error for TranscodeError {}

/// Where the FFmpeg executable used for live audio remuxing comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FfmpegSource {
    /// Explicitly configured in `transcode.command`.
    Configured(PathBuf),
    /// Bundled alongside the application executable or inside `PhairDLNA.app`.
    Bundled(PathBuf),
    /// Found in standard system locations or `PATH`.
    System(PathBuf),
    /// No FFmpeg executable was found.
    Missing,
}

impl FfmpegSource {
    /// Returns the resolved executable path, if any.
    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::Configured(path) | Self::Bundled(path) | Self::System(path) => Some(path),
            Self::Missing => None,
        }
    }
}

/// Resolves the FFmpeg executable to run: explicit config first, then bundled, then system.
pub fn resolve_ffmpeg_command(configured: Option<&str>) -> Option<PathBuf> {
    detect_ffmpeg(configured).path().map(Path::to_path_buf)
}

/// Detects which FFmpeg binary is available for live audio remuxing.
pub fn detect_ffmpeg(configured: Option<&str>) -> FfmpegSource {
    if let Some(explicit) = configured.map(str::trim).filter(|value| !value.is_empty()) {
        return FfmpegSource::Configured(PathBuf::from(explicit));
    }
    if let Some(bundled) = find_bundled_ffmpeg() {
        return FfmpegSource::Bundled(bundled);
    }
    if let Some(system) = find_system_ffmpeg() {
        return FfmpegSource::System(system);
    }
    FfmpegSource::Missing
}

fn find_bundled_ffmpeg() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let candidates = [
        dir.join("ffmpeg"),
        dir.join("../Resources/ffmpeg"),
        PathBuf::from("/Applications/PhairDLNA.app/Contents/MacOS/ffmpeg"),
    ];
    candidates.into_iter().find(|path| path.is_file())
}

fn find_system_ffmpeg() -> Option<PathBuf> {
    let fixed = [
        "/opt/homebrew/bin/ffmpeg",
        "/usr/local/bin/ffmpeg",
        "/usr/bin/ffmpeg",
    ];
    if let Some(found) = fixed.into_iter().map(PathBuf::from).find(|p| p.is_file()) {
        return Some(found);
    }
    let path_var = std::env::var_os("PATH")?;
    std::env::split_paths(&path_var)
        .map(|dir| dir.join("ffmpeg"))
        .find(|candidate| candidate.is_file())
}

/// Builds the ffmpeg argument vector for a live audio remux.
///
/// Video packets are copied unchanged while audio is encoded to `audio_codec`;
/// MPEG-TS is written to stdout so B-frame timestamps stay monotonic and the
/// daemon can stream cleanly to DLNA renderers.
/// The returned values are individual argv entries and must never be joined
/// into a shell command.
pub fn build_audio_remux_args(
    input_path: &Path,
    start_seconds: Option<f64>,
    audio_codec: &str,
) -> Vec<String> {
    let mut args = Vec::with_capacity(22);
    args.extend(["-protocol_whitelist".to_owned(), "file".to_owned()]);
    if let Some(seconds) = start_seconds.filter(|seconds| seconds.is_finite() && *seconds >= 0.0) {
        args.extend(["-ss".to_owned(), seconds.to_string()]);
    }
    args.extend([
        "-i".to_owned(),
        input_path.to_string_lossy().into_owned(),
        "-map".to_owned(),
        "0:v:0".to_owned(),
        "-map".to_owned(),
        "0:a:0".to_owned(),
        "-sn".to_owned(),
        "-c:v".to_owned(),
        "copy".to_owned(),
        "-c:a".to_owned(),
        audio_codec.to_owned(),
        "-ar".to_owned(),
        "48000".to_owned(),
        "-af".to_owned(),
        "aformat=channel_layouts=mono|stereo|3.0|4.0|5.0|5.1".to_owned(),
        "-f".to_owned(),
        "mpegts".to_owned(),
        "-".to_owned(),
    ]);
    args
}

/// Starts the executable configured for optional transcoding.
#[derive(Debug, Clone)]
pub struct TranscodeRunner {
    enabled: bool,
    command: Option<String>,
    timeout: Duration,
}

impl From<&TranscodeSection> for TranscodeRunner {
    fn from(section: &TranscodeSection) -> Self {
        Self {
            enabled: section.enabled,
            command: section.command.clone(),
            timeout: Duration::from_secs(section.max_process_duration_seconds),
        }
    }
}

impl TranscodeRunner {
    /// Creates a runner from the typed transcode configuration.
    pub fn new(section: &TranscodeSection) -> Self {
        Self::from(section)
    }

    /// Starts the configured executable with each argument passed separately.
    ///
    /// No shell is started. If transcoding is disabled or no executable is
    /// configured, this returns an explicit error and starts no child.
    pub fn spawn(&self, args: &[&str]) -> Result<TranscodeChild, TranscodeError> {
        if !self.enabled {
            return Err(TranscodeError::Disabled);
        }
        let command = self
            .command
            .as_deref()
            .ok_or(TranscodeError::MissingCommand)?;
        let mut process = Command::new(command);
        process
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = process.spawn().map_err(TranscodeError::Spawn)?;
        Ok(TranscodeChild {
            child,
            timeout: self.timeout,
        })
    }
}

/// A running transcoder process that must be waited on or cancelled.
#[derive(Debug)]
pub struct TranscodeChild {
    child: Child,
    timeout: Duration,
}

impl TranscodeChild {
    /// Waits for the child, checking cancellation and the configured time limit.
    pub fn wait(mut self, cancelled: &AtomicBool) -> Result<ExitStatus, TranscodeError> {
        let started = Instant::now();
        loop {
            if cancelled.load(Ordering::Acquire) {
                return self.terminate(TranscodeError::Cancelled);
            }
            if started.elapsed() >= self.timeout {
                return self.terminate(TranscodeError::TimedOut);
            }
            match self.child.try_wait().map_err(TranscodeError::Process)? {
                Some(status) if status.success() => return Ok(status),
                Some(status) => return Err(TranscodeError::Failed(status)),
                None => thread::sleep(Duration::from_millis(10)),
            }
        }
    }

    /// Kills and reaps the child immediately.
    pub fn cancel(mut self) -> Result<(), TranscodeError> {
        self.terminate(TranscodeError::Cancelled).map(|_| ())
    }

    fn terminate(&mut self, reason: TranscodeError) -> Result<ExitStatus, TranscodeError> {
        match self.child.try_wait().map_err(TranscodeError::Process)? {
            Some(_) => Err(reason),
            None => {
                self.child.kill().map_err(TranscodeError::Process)?;
                self.child.wait().map_err(TranscodeError::Process)?;
                Err(reason)
            }
        }
    }
}

#[cfg(test)]
#[path = "transcode/tests.rs"]
mod tests;
