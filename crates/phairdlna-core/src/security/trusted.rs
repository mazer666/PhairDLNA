//! The clients that may make the server start an external process.
//!
//! What: the list of the clients that are trusted with the transcoder, and
//!       the rule that reads one entry of that list.
//! Why: the transcoder is the only part of the server that starts a child
//!      process. A client on the network writes its own `User-Agent`, and a
//!      header is not an address: without a list of trusted clients, any host
//!      on the network can make the server run a program (`S-01`, `SEC-063`).
//! Example: the entry `192.168.1.50` trusts the client of that address; the
//!          entry `192.168.1.50=lg-webos` trusts the same address and says
//!          that the quirks of the television of LG are handled for it.
//!
//! **The address is the trust.** An entry that names a client family — the
//! identifier of a device profile — names no address, because the family is
//! written by the client itself. Such an entry therefore trusts nobody with
//! the transcoder; it only says which quirks the server handles for that
//! family. A list that names families and no address trusts nobody at all,
//! and that is the safe reading of a list the user wrote.

use std::net::IpAddr;

use super::access::ClientAccess;

/// The clients that may make the server start an external process.
#[derive(Debug, Clone, Default)]
pub struct TrustedClients {
    /// The addresses that are trusted.
    access: ClientAccess,
    /// Whether the user named a client at all.
    ///
    /// The flag separates "the user trusts every client" from "the user named
    /// clients, and none of them is an address": the second case trusts
    /// nobody.
    named: bool,
}

impl TrustedClients {
    /// Reads the list of the trusted clients.
    ///
    /// The list is the one of the configuration. An entry that cannot be read
    /// is an error: a list that is silently ignored is a list the user
    /// believes in and that does not exist (`CFG-002`).
    pub fn new(entries: &[String]) -> Result<Self, String> {
        let mut addresses = Vec::new();
        for entry in entries {
            if let Some(address) = read_entry(entry)? {
                addresses.push(address);
            }
        }
        let access = ClientAccess::new(&addresses)?;
        Ok(Self {
            access,
            named: !entries.is_empty(),
        })
    }

    /// Whether the user named no client.
    ///
    /// An empty list trusts every client: the user who names nobody asks for
    /// no restriction, and the server keeps the behaviour of the local
    /// network.
    pub fn is_empty(&self) -> bool {
        !self.named
    }

    /// Whether the client at the address may make the server start a process.
    ///
    /// A client whose address the server does not know is not trusted: a
    /// request that arrives without an address is refused the right to start
    /// a process, because the server cannot prove who sent it.
    pub fn admits(&self, address: Option<&IpAddr>) -> bool {
        if self.is_empty() {
            return true;
        }
        if self.access.is_empty() {
            return false;
        }
        match address {
            Some(address) => self.access.admits(address),
            None => false,
        }
    }
}

/// Reads one entry of the list of the trusted clients.
///
/// The entry may name an address (`192.168.1.50`), a network
/// (`192.168.1.0/24`), every client (`any`), a client family (`lg-webos`), or
/// an address bound to a family (`192.168.1.50=lg-webos`).
///
/// The answer is the address the entry names, if it names one. An entry that
/// names a family and no address answers `None`: the family is written by the
/// client, and a header is not an address.
///
/// An entry that cannot be read is an error, and the reason says what is
/// wrong with it.
pub fn read_entry(entry: &str) -> Result<Option<String>, String> {
    let trimmed = entry.trim();
    if trimmed.is_empty() {
        return Err(
            "is empty; expected an address, a network, a known device profile identifier or \
             client=profile mapping"
                .to_owned(),
        );
    }
    if let Some((client, profile)) = trimmed.split_once('=') {
        check_profile(profile.trim())?;
        return address_of(client.trim());
    }
    if crate::profile::is_known_profile(trimmed) {
        return Ok(None);
    }
    match address_of(trimmed)? {
        Some(address) => Ok(Some(address)),
        None => Err(unknown_profile(trimmed)),
    }
}

/// The address the text names, when it names one.
///
/// The text is an address (`192.168.1.50`), a network (`192.168.1.0/24`) or
/// every client (`any`). A text that names none of these answers `None`; a
/// text that wanted to be an address and could not be read is an error.
fn address_of(text: &str) -> Result<Option<String>, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let entries = [trimmed.to_owned()];
    match ClientAccess::new(&entries) {
        Ok(_) => Ok(Some(trimmed.to_owned())),
        Err(reason) => {
            if looks_like_an_address(trimmed) {
                Err(reason)
            } else {
                Ok(None)
            }
        }
    }
}

/// Whether the text wants to be an address.
///
/// The text of a family is a name such as `lg-webos`, and the text of an
/// address carries a dot, a colon or a prefix.
fn looks_like_an_address(text: &str) -> bool {
    text.contains('.') || text.contains('/') || text.contains(':')
}

/// Checks that the profile of an entry is one the server knows.
fn check_profile(profile: &str) -> Result<(), String> {
    if crate::profile::is_known_profile(profile) {
        return Ok(());
    }
    Err(unknown_profile(profile))
}

/// The reason of an entry that names a family the server does not know.
fn unknown_profile(profile: &str) -> String {
    let known = crate::profile::KNOWN_PROFILE_IDS.join(", ");
    format!("names unknown device profile \"{profile}\"; known profiles are: [{known}]")
}

#[cfg(test)]
mod tests {
    use super::{read_entry, TrustedClients};
    use std::net::IpAddr;

    /// The list of the entries of the configuration.
    fn trusted(entries: &[&str]) -> TrustedClients {
        let entries: Vec<String> = entries.iter().map(|entry| (*entry).to_owned()).collect();
        TrustedClients::new(&entries).expect("the list is usable")
    }

    /// An address of the test.
    fn address(text: &str) -> IpAddr {
        text.parse().expect("an address")
    }

    /// An empty list trusts every client: the user named nobody.
    #[test]
    fn the_empty_list_trusts_every_client() {
        let list = trusted(&[]);
        assert!(list.is_empty());
        assert!(list.admits(Some(&address("192.168.1.20"))));
    }

    /// An address trusts itself and nobody else.
    #[test]
    fn an_address_trusts_itself_only() {
        let list = trusted(&["192.168.1.20"]);
        assert!(!list.is_empty());
        assert!(list.admits(Some(&address("192.168.1.20"))));
        assert!(!list.admits(Some(&address("192.168.1.21"))));
    }

    /// A network trusts every address of it.
    #[test]
    fn a_network_trusts_its_addresses() {
        let list = trusted(&["192.168.1.0/24"]);
        assert!(list.admits(Some(&address("192.168.1.99"))));
        assert!(!list.admits(Some(&address("192.168.2.1"))));
    }

    /// The word "any" trusts every client.
    #[test]
    fn the_word_any_trusts_every_client() {
        let list = trusted(&["any"]);
        assert!(list.admits(Some(&address("203.0.113.7"))));
    }

    /// The negative case: a client family names no address, and a header the
    /// client writes is not an address. Such a list trusts nobody.
    #[test]
    fn a_family_alone_trusts_nobody() {
        let list = trusted(&["lg-webos"]);
        assert!(!list.is_empty());
        assert!(!list.admits(Some(&address("192.168.1.20"))));
    }

    /// The negative case: a request without an address is not trusted.
    #[test]
    fn a_client_without_an_address_is_not_trusted() {
        let list = trusted(&["192.168.1.20"]);
        assert!(!list.admits(None));
    }

    /// An address bound to a family trusts the address.
    #[test]
    fn an_address_bound_to_a_family_trusts_the_address() {
        let list = trusted(&["192.168.1.50=quirky-client"]);
        assert!(list.admits(Some(&address("192.168.1.50"))));
        assert!(!list.admits(Some(&address("192.168.1.51"))));
    }

    /// The negative case: an unknown family is an error.
    #[test]
    fn an_unknown_family_is_an_error() {
        let entries = vec!["unknown-gadget-v1".to_owned()];
        assert!(TrustedClients::new(&entries).is_err());
    }

    /// The negative case: an address that cannot be read is an error.
    #[test]
    fn an_address_that_cannot_be_read_is_an_error() {
        let entries = vec!["192.168.1.0/33".to_owned()];
        assert!(TrustedClients::new(&entries).is_err());
    }

    /// The negative case: an empty entry is an error.
    #[test]
    fn an_empty_entry_is_an_error() {
        let entries = vec!["   ".to_owned()];
        assert!(TrustedClients::new(&entries).is_err());
    }

    /// The negative case: the error names the family the server does not know.
    #[test]
    fn the_error_names_the_unknown_family() {
        let error = read_entry("unknown-gadget-v1").expect_err("the family is unknown");
        assert!(error.contains("unknown device profile \"unknown-gadget-v1\""));
        assert!(error.contains("known profiles are:"));
    }

    /// The positive case: an entry that names a family and no address carries
    /// no address.
    #[test]
    fn an_entry_that_names_a_family_carries_no_address() {
        assert_eq!(read_entry("lg-webos").expect("the family is known"), None);
    }
}
