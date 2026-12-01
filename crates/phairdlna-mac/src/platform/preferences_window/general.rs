//! Read-only General tab assembled from small visual cards.
//!
//! What: presents server identity, shared folders and audio compatibility.
//! Why: users need a readable summary without editing server configuration here.
//! Example: an unreadable file shows unavailable values instead of defaults.

mod cards;
mod folders;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::NSTabViewItem;
use phairdlna_core::config::Config;

pub(super) struct GeneralTab {
    pub(super) tab: Retained<NSTabViewItem>,
}

pub(super) fn build_general_tab(
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &crate::text::Strings,
    target: &crate::platform::bridge::MenuTarget,
) -> GeneralTab {
    cards::build(marker, config, available, strings, target)
}
