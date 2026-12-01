//! Unit tests for catalogue builds.

use super::build_with_cancellation;
use crate::catalogue::volumes::VolumeRegistry;
use crate::config::{MediaRoot, SymlinkPolicy};
use crate::platform::LocalFileSystem;
use std::sync::atomic::{AtomicBool, Ordering};

/// A cancellation already requested prevents any root from being scanned.
#[test]
fn catalogue_build_stops_cooperatively_when_cancelled() {
    let folder = tempfile::tempdir().expect("temporary media root");
    let roots = [MediaRoot {
        name: "Media".to_owned(),
        path: folder.path().to_string_lossy().into_owned(),
        exclude: Vec::new(),
        symlink_policy: None,
    }];
    let cancellation = AtomicBool::new(true);
    let outcome = build_with_cancellation(
        &roots,
        SymlinkPolicy::default(),
        &LocalFileSystem,
        &mut VolumeRegistry::default(),
        &cancellation,
    );

    assert!(outcome.cancelled);
    assert_eq!(outcome.catalogue.roots().len(), 0);
    assert!(cancellation.load(Ordering::Acquire));
}
