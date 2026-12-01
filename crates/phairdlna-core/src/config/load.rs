//! Reading, writing and migrating the configuration.
//!
//! What: the functions that turn a file into a validated `Config` and back.
//! Why: the configuration is the one thing every other part of the server
//!      depends on, so it is loaded once, validated once, and never read
//!      again from a second place.
//! Example: `Config::load(path)` returns the validated configuration or a
//!      `ConfigError` that says what to change.

use std::path::{Path, PathBuf};

use super::defaults::{Config, CURRENT_SCHEMA_VERSION};
use super::error::ConfigError;
use super::validate;

/// The environment variable that names the configuration file.
pub const CONFIG_PATH_ENV: &str = "PHAIRDLNA_CONFIG";

/// The configuration file name inside the user's configuration directory.
pub const DEFAULT_CONFIG_FILE_NAME: &str = "config.toml";

impl Config {
    /// Reads, parses, migrates and validates a configuration file.
    ///
    /// The order matters: the file is parsed first, then migrated, then
    /// validated. A file that cannot be parsed produces a parse error; a file
    /// that parses but is wrong produces a field error.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path)
            .map_err(|source| ConfigError::document(read_failure(path, &source)))?;
        let mut config: Self = toml::from_str(&text)
            .map_err(|error| ConfigError::document(parse_failure(path, &error)))?;
        config.migrate()?;
        validate::validate(&config)?;
        Ok(config)
    }

    /// Parses, migrates and validates a configuration from a string.
    ///
    /// Used by the tests and by the `config validate` command, which must be
    /// able to check a document that is not on disk yet.
    pub fn from_str(text: &str, origin: &str) -> Result<Self, ConfigError> {
        let mut config: Self = toml::from_str(text)
            .map_err(|error| ConfigError::document(parse_failure(Path::new(origin), &error)))?;
        config.migrate()?;
        validate::validate(&config)?;
        Ok(config)
    }

    /// Parses, migrates and validates a configuration from inline text.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        Self::from_str(text, "inline")
    }

    /// Writes the configuration, with its schema version.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        let text = self.render()?;
        write_atomically(path, &text)
    }

    /// Renders the configuration as the TOML text that would be written.
    ///
    /// The format belongs to the core, so that every caller renders the same
    /// document the same way — a second serialiser is a second dialect.
    pub fn render(&self) -> Result<String, ConfigError> {
        toml::to_string_pretty(self).map_err(|error| {
            ConfigError::document(format!("cannot serialise the configuration: {error}"))
        })
    }

    /// Brings the document up to the current schema version.
    ///
    /// A document from an older known version is migrated in memory and the
    /// migration is reported. A document from a **newer** version is refused:
    /// this build cannot know what the newer one means, and guessing would be
    /// worse than stopping.
    pub fn migrate(&mut self) -> Result<(), ConfigError> {
        if self.schema_version > CURRENT_SCHEMA_VERSION {
            return Err(ConfigError::document(format!(
                "the configuration declares schema version {} but this build understands at \
                 most version {CURRENT_SCHEMA_VERSION}; upgrade PhairDLNA or use a matching \
                 configuration file",
                self.schema_version
            )));
        }
        if self.schema_version < CURRENT_SCHEMA_VERSION {
            self.schema_version = CURRENT_SCHEMA_VERSION;
        }
        Ok(())
    }

    /// Whether the document had to be migrated to be understood.
    pub fn needs_migration(&self) -> bool {
        self.schema_version < CURRENT_SCHEMA_VERSION
    }
}

/// The path of the configuration file.
///
/// The command line wins over the environment variable, which wins over the
/// default location in the user's configuration directory. `CFG-001` asks for
/// exactly one file, and this is how it is found.
pub fn resolve_path(cli_path: Option<&Path>) -> PathBuf {
    if let Some(path) = cli_path {
        return path.to_path_buf();
    }
    if let Some(raw) = std::env::var_os(CONFIG_PATH_ENV) {
        return PathBuf::from(raw);
    }
    default_path()
}

/// The default location of the configuration file.
pub fn default_path() -> PathBuf {
    super::paths::user_config_dir().join(DEFAULT_CONFIG_FILE_NAME)
}

/// The message for a file that cannot be read.
fn read_failure(path: &Path, source: &std::io::Error) -> String {
    format!(
        "cannot read the configuration file \"{}\": {source}",
        path.display()
    )
}

/// The message for a file that cannot be parsed.
fn parse_failure(path: &Path, error: &toml::de::Error) -> String {
    format!(
        "the configuration file \"{}\" cannot be parsed: {error}",
        path.display()
    )
}

/// Writes a file atomically: to a temporary file, then a rename.
///
/// A half-written configuration file is worse than no configuration file, so
/// the old file survives a failure (`REL-005`).
fn write_atomically(path: &Path, text: &str) -> Result<(), ConfigError> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|source| {
        ConfigError::document(format!(
            "cannot create the directory \"{}\": {source}",
            parent.display()
        ))
    })?;
    let temporary = parent.join(format!(
        "{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    write_private(&temporary, text).map_err(|source| {
        ConfigError::document(format!(
            "cannot write \"{}\": {source}",
            temporary.display()
        ))
    })?;
    std::fs::rename(&temporary, path).map_err(|source| {
        ConfigError::document(format!("cannot replace \"{}\": {source}", path.display()))
    })
}

/// The mode of the configuration file: the owner reads it, nobody else does.
#[cfg(unix)]
const FILE_MODE: u32 = 0o600;

/// Writes the staging file of the configuration with a private mode.
///
/// The configuration holds the paths of the library, the rules of the server
/// and the list of the trusted clients. No other account of the machine has a
/// reason to read it, so on Unix the staging file is written `0600` — before
/// the rename, so that the file the user sees is never readable by the
/// others (`SEC-096`).
#[cfg(unix)]
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(FILE_MODE)
        .open(path)?;
    file.write_all(text.as_bytes())?;
    drop(file);
    // A staging file that already existed keeps the mode it had, so the
    // permissions are set again after the write.
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(FILE_MODE))
}

/// Writes the staging file of the configuration.
///
/// The platforms that have no file modes write the file as they write every
/// other file.
#[cfg(not(unix))]
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    std::fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::Config;

    /// A configuration that may be written.
    fn sample() -> Config {
        Config::parse("schema_version = 1\n[server]\ndevice_name = \"Living room\"\n")
            .expect("the configuration is valid")
    }

    /// The configuration file is private to the user of the machine.
    ///
    /// The file holds the paths of the library and the rules of the server,
    /// and no other account of the machine has a reason to read them.
    #[cfg(unix)]
    #[test]
    fn the_configuration_file_is_written_with_a_private_mode() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().expect("a temporary directory");
        let path = directory.path().join("config.toml");
        sample().save(&path).expect("the configuration is written");

        let mode = std::fs::metadata(&path)
            .expect("the file exists")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the configuration file is private");
    }

    /// A configuration file that was readable becomes private again.
    ///
    /// The file of an earlier version was written `0644`; the write of today
    /// must tighten it, or the old mode would survive every save.
    #[cfg(unix)]
    #[test]
    fn an_existing_configuration_file_is_tightened() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().expect("a temporary directory");
        let path = directory.path().join("config.toml");
        std::fs::write(&path, "schema_version = 1\n").expect("the file is written");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
            .expect("the mode is set");

        sample().save(&path).expect("the configuration is written");

        let mode = std::fs::metadata(&path)
            .expect("the file exists")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the configuration file is private");
    }
}
