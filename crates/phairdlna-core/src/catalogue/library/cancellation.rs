//! Cancellation-aware entry point for catalogue construction.

use std::sync::atomic::AtomicBool;

use crate::config::{MediaRoot, SymlinkPolicy};
use crate::platform::FileSystem;

use super::Catalogue;
use crate::catalogue::volumes::VolumeRegistry;

impl Catalogue {
    /// Builds the catalogue while cooperatively observing cancellation.
    pub fn build_with_cancellation(
        roots: &[MediaRoot],
        symlink_policy: SymlinkPolicy,
        filesystem: &dyn FileSystem,
        registry: &mut VolumeRegistry,
        cancellation: &AtomicBool,
    ) -> super::super::builder::BuildOutcome {
        super::super::builder::build_with_cancellation(
            roots,
            symlink_policy,
            filesystem,
            registry,
            cancellation,
        )
    }
}
