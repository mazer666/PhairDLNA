//! The pseudonyms that replace the private values of a log record.
//!
//! What: the mapping from a path, a client address or a device identifier to
//!       a stable pseudonym, and the function that applies it to a record.
//! Why: the log is the one place where the server says what it does, and it
//!       must not become a file that lists the user's home directory and the
//!       addresses of their neighbours (`SEC-094`, `SEC-093`). A pseudonym
//!       keeps the record useful — the same path is still the same path — and
//!       keeps it private.
//! Example: the path `/Users/me/Movies` becomes `<path:1>` in every record
//!       that names it, and the file names its owner no longer.
//!
//! **How a value is recognised.** A value is a path when it starts with a
//! separator, an address when it is an IPv4 or IPv6 literal, and a device
//! identifier when it is a UUID. Everything else is left alone: a log that
//! redacts everything is a log nobody reads.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::Path;
use std::sync::Mutex;

/// What a redacted value was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Kind {
    /// A path on the file system.
    Path,
    /// The address of a client.
    Address,
    /// The identifier of the device.
    Device,
}

impl Kind {
    /// The name the pseudonym carries.
    fn name(self) -> &'static str {
        match self {
            Kind::Path => "path",
            Kind::Address => "address",
            Kind::Device => "device",
        }
    }
}

/// The pseudonyms of the values that were redacted.
///
/// The map grows as new values are seen, and every value keeps its pseudonym
/// for the life of the process: the same path is the same `<path:1>` in every
/// record.
#[derive(Debug, Default)]
pub struct Redactor {
    /// The pseudonyms, one map per kind.
    names: Mutex<HashMap<(Kind, String), String>>,
    /// How many pseudonyms of each kind were handed out.
    counters: Mutex<HashMap<Kind, usize>>,
}

impl Redactor {
    /// Builds a redactor that has handed out no pseudonym yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The pseudonym of a value, and the pseudonym it keeps from now on.
    ///
    /// A value that was never seen gets the next free pseudonym of its kind.
    fn pseudonym(&self, kind: Kind, value: &str) -> String {
        let key = (kind, value.to_owned());
        let mut names = self.names.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(existing) = names.get(&key) {
            return existing.clone();
        }
        let mut counters = self
            .counters
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let counter = counters.entry(kind).or_insert(0);
        *counter += 1;
        let name = format!("<{}:{}>", kind.name(), counter);
        names.insert(key, name.clone());
        name
    }

    /// The pseudonym of a path.
    pub fn path(&self, path: &Path) -> String {
        self.pseudonym(Kind::Path, &path.to_string_lossy())
    }

    /// The pseudonym of a client address.
    pub fn address(&self, address: &IpAddr) -> String {
        self.pseudonym(Kind::Address, &address.to_string())
    }

    /// The pseudonym of a device identifier.
    pub fn device(&self, identifier: &str) -> String {
        self.pseudonym(Kind::Device, identifier)
    }

    /// Redacts a value, whatever it is.
    ///
    /// A value that is not a path, an address or a device identifier is left
    /// as it is: the number of a port and the name of a service are not
    /// private.
    pub fn value(&self, value: &str) -> String {
        if let Some((kind, _)) = classify(value) {
            return self.pseudonym(kind, value);
        }
        value
            .split_inclusive(char::is_whitespace)
            .map(|part| self.redact_token(part))
            .collect()
    }

    /// Redacts one path-like token while retaining surrounding punctuation.
    fn redact_token(&self, token: &str) -> String {
        let is_token_character = |character: char| {
            character.is_alphanumeric() || matches!(character, '/' | '\\' | '.' | '_' | '-')
        };
        let start = token
            .find(|character: char| is_token_character(character))
            .unwrap_or(token.len());
        let end = token
            .rfind(|character: char| is_token_character(character))
            .map_or(start, |position| {
                position + token[position..].chars().next().map_or(0, char::len_utf8)
            });
        if start >= end {
            return token.to_owned();
        }
        let candidate = &token[start..end];
        let replacement = classify(candidate)
            .map(|(kind, _)| self.pseudonym(kind, candidate))
            .unwrap_or_else(|| candidate.to_owned());
        format!("{}{}{}", &token[..start], replacement, &token[end..])
    }

    /// Redacts every field of a record.
    ///
    /// The pairs are the fields of the record; the result is the same pairs
    /// with the private values replaced. The message itself is not redacted:
    /// it is written by the code and names no path.
    pub fn fields(&self, fields: &[(&str, &str)]) -> Vec<(String, String)> {
        fields
            .iter()
            .map(|(name, value)| ((*name).to_owned(), self.value(value)))
            .collect()
    }
}

/// What a value is, if it is anything the redactor knows.
///
/// The order matters: a path is checked first, because a path may contain
/// something that looks like an address.
fn classify(value: &str) -> Option<(Kind, &str)> {
    // A URL names a place on the network, not a place on the disk of the
    // user: the base URL of the server belongs in the log, so that the user
    // can see where the server is.
    if is_url(value) {
        return None;
    }
    let absolute_path = value.starts_with('/') || value.starts_with('\\');
    let path_token = !value.chars().any(char::is_whitespace) && looks_like_path(value);
    if absolute_path || path_token {
        return Some((Kind::Path, value));
    }
    if is_address(value) {
        return Some((Kind::Address, value));
    }
    if looks_like_uuid(value) {
        return Some((Kind::Device, value));
    }
    None
}

/// Whether a value is a URL.
fn is_url(value: &str) -> bool {
    value.contains("://")
}

/// Whether a value is an address of a client, with or without a port.
///
/// The port is the part a client adds to an address it puts into a header or
/// a log record, and it must not keep the address from being recognised.
fn is_address(value: &str) -> bool {
    if value.parse::<IpAddr>().is_ok() {
        return true;
    }
    let host = match value.rfind(':') {
        Some(position) if !value[position..].contains(']') => &value[..position],
        _ => return false,
    };
    host.trim_matches(|c| c == '[' || c == ']')
        .parse::<IpAddr>()
        .is_ok()
}

/// Whether a value is a path on the file system.
///
/// A path is absolute, or it is relative and carries a separator, so that
/// `film.mkv` is a file name and `Movies/film.mkv` is a path.
fn looks_like_path(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    if value.starts_with('/') || value.starts_with('\\') {
        return true;
    }
    value.contains('/') || value.contains('\\') || is_bare_filename(value)
}

/// Whether a token has a filename extension but no path separator.
fn is_bare_filename(value: &str) -> bool {
    value.rsplit_once('.').is_some_and(|(stem, extension)| {
        !stem.is_empty()
            && !extension.is_empty()
            && extension
                .chars()
                .all(|character| character.is_ascii_alphabetic())
    })
}

/// Whether a value is a UUID.
///
/// The shape is eight hexadecimal digits, four dashes and three groups of
/// hexadecimal digits — the shape of the unique device name (`SEC-096`).
fn looks_like_uuid(value: &str) -> bool {
    let groups: Vec<&str> = value.split('-').collect();
    if groups.len() != 5 {
        return false;
    }
    let widths = [8, 4, 4, 4, 12];
    groups
        .iter()
        .zip(widths.iter())
        .all(|(group, width)| group.len() == *width && group.chars().all(|c| c.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests;
