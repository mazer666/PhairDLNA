//! The settings of the server that the overview may change.
//!
//! What: reads the settings of the server, changes them and writes them back.
//! Why: a change of the configuration must be validated before it is written
//!      and must be written atomically, and a file that cannot be read must
//!      never be replaced by a half-written one (`CFG-002`).
//! Example: saving the server name loads the configuration, changes the name
//!          and the port, validates the document and writes it atomically.
//!
//! **The application writes only what it knows.** Every change starts from
//! the file on the disk, so that a setting the application does not show is
//! never lost.

use crate::model::ServerState;
use phairdlna_core::config::{validate, Config};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener};

use crate::app::App;

/// The settings of the server that the overview shows and changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerSettings {
    /// The name a client sees in its device list.
    pub device_name: String,
    /// The TCP port the media server listens on.
    pub http_port: u16,
    /// The folders the server shares.
    pub roots: Vec<ConfiguredRoot>,
}

/// One folder the server shares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredRoot {
    /// The name a client sees for this folder.
    pub name: String,
    /// The absolute path of the folder.
    pub path: String,
}

/// Why a change of the settings did not reach the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsError {
    /// The configuration file cannot be read.
    Unreadable,
    /// The server name is empty.
    EmptyName,
    /// The port is not a number between 1 and 65535.
    InvalidPort,
    /// The document does not pass the validation of the project.
    Invalid,
    /// One value has a malformed type or an unknown option.
    InvalidField,
    /// The configuration file cannot be written.
    Unwritable,
    /// The server is not known to be stopped.
    ServerNotStopped,
    /// The configured media port could not be verified as unused.
    ServerStatusUnknown,
    /// The selected replacement media port is already in use.
    PortInUse,
    /// The file changed after the editor was opened.
    Conflict,
}

impl SettingsError {
    /// The key of the text that explains the failure to the user.
    ///
    /// The reason is a key and not a sentence, because every text the user
    /// reads lives in a resource file of the language of the user (`UX-020`).
    pub fn notice_key(self) -> &'static str {
        match self {
            Self::Unreadable => "error.configuration_unreadable",
            Self::EmptyName => "error.settings_name_invalid",
            Self::InvalidPort => "error.settings_port_invalid",
            Self::Invalid => "error.settings_invalid",
            Self::InvalidField => "prefs.expert_invalid",
            Self::Unwritable => "error.settings_not_saved",
            Self::ServerNotStopped => "prefs.expert_server_active",
            Self::ServerStatusUnknown => "prefs.expert_server_active",
            Self::PortInUse => "prefs.expert_port_conflict",
            Self::Conflict => "prefs.expert_conflict",
        }
    }
}

impl App {
    /// The settings of the server, as the configuration file holds them.
    ///
    /// The answer holds empty values when the configuration cannot be read:
    /// the overview then shows that it does not know the values, and the
    /// button that saves them refuses to write a file it could not read.
    pub fn settings(&self) -> ServerSettings {
        let Ok(config) = Config::load(&self.config_path) else {
            return ServerSettings::default();
        };
        ServerSettings {
            device_name: config.server.device_name,
            http_port: config.server.http_port,
            roots: config
                .library
                .roots
                .iter()
                .map(|root| ConfiguredRoot {
                    name: root.name.clone(),
                    path: root.path.clone(),
                })
                .collect(),
        }
    }

    /// Saves the server name and the port the user typed.
    ///
    /// The configuration is loaded, the two values are changed, the document is
    /// validated and only then written — atomically, so that a server that
    /// reads the file while it is written never sees half a document.
    pub fn save_settings(
        &mut self,
        device_name: &str,
        http_port: &str,
    ) -> Result<(), SettingsError> {
        let original = Config::load(&self.config_path).map_err(|_| SettingsError::Unreadable)?;
        let mut config = original.clone();
        let name = device_name.trim();
        if name.is_empty() {
            return Err(SettingsError::EmptyName);
        }
        let port = http_port
            .trim()
            .parse::<u16>()
            .map_err(|_| SettingsError::InvalidPort)?;
        if port == 0 {
            return Err(SettingsError::InvalidPort);
        }
        config.server.device_name = name.to_owned();
        config.server.http_port = port;
        validate(&config).map_err(|_| SettingsError::Invalid)?;
        let _original_port = self.reserve_server_port(&original)?;
        let _new_port = if original.server.http_port != config.server.http_port {
            Some(self.reserve_server_port(&config)?)
        } else {
            None
        };
        config
            .save(&self.config_path)
            .map_err(|_| SettingsError::Unwritable)?;
        Ok(())
    }

    /// Saves a fully validated expert configuration based on the file the editor read.
    pub fn save_expert_config(
        &mut self,
        expected: &Config,
        candidate: &Config,
    ) -> Result<(), SettingsError> {
        let current = Config::load(&self.config_path).map_err(|_| SettingsError::Unreadable)?;
        if &current != expected {
            return Err(SettingsError::Conflict);
        }
        validate(candidate).map_err(|_| SettingsError::Invalid)?;
        self.check_candidate_port(&current, candidate)?;
        candidate
            .save(&self.config_path)
            .map_err(|_| SettingsError::Unwritable)
    }

    fn check_candidate_port(
        &self,
        current: &Config,
        candidate: &Config,
    ) -> Result<(), SettingsError> {
        if current.server.http_port == candidate.server.http_port {
            return Ok(());
        }
        check_port_available(candidate.server.http_port)
    }

    /// Refuses configuration writes while the service is active or uncertain.
    ///
    /// The admin API can be disabled, so its absence alone cannot establish
    /// that the media server stopped. Binding the configured loopback port
    /// checks the actual wildcard HTTP listener without sending a request.
    pub(crate) fn verify_server_stopped(&self, config: &Config) -> Result<(), SettingsError> {
        self.reserve_server_port(config).map(drop)
    }

    /// Temporarily reserves the HTTP port while a configuration write runs.
    pub(crate) fn reserve_server_port(
        &self,
        config: &Config,
    ) -> Result<TcpListener, SettingsError> {
        if self.snapshot.state != ServerState::Stopped {
            return Err(SettingsError::ServerNotStopped);
        }
        match TcpListener::bind(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            config.server.http_port,
        )) {
            Ok(listener) => Ok(listener),
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
                Err(SettingsError::ServerNotStopped)
            }
            Err(_) => Err(SettingsError::ServerStatusUnknown),
        }
    }
}

fn check_port_available(port: u16) -> Result<(), SettingsError> {
    map_port_check(TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)).map(drop))
}

fn map_port_check(result: std::io::Result<()>) -> Result<(), SettingsError> {
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            Err(SettingsError::PortInUse)
        }
        Err(_) => Err(SettingsError::ServerStatusUnknown),
    }
}

#[cfg(test)]
mod tests {
    use super::{map_port_check, SettingsError};

    #[test]
    fn an_occupied_replacement_port_is_reported_as_a_conflict() {
        let occupied = Err(std::io::Error::from(std::io::ErrorKind::AddrInUse));
        assert_eq!(map_port_check(occupied), Err(SettingsError::PortInUse));
    }

    #[test]
    fn an_unverifiable_replacement_port_is_reported_as_unknown() {
        let denied = Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        assert_eq!(
            map_port_check(denied),
            Err(SettingsError::ServerStatusUnknown)
        );
    }
}
