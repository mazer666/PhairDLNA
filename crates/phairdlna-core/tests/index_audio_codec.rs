//! The codec of the sound track of a file in the index of the catalogue.
//!
//! What: writes a catalogue with a Matroska file into the index, reads it back
//!       and checks that the codec of the sound track is still there.
//! Why: the server reads the codec of a file from the index when it answers a
//!      browse, and the index is the copy of the catalogue that survives the
//!      restart of the server. A codec that is lost on the way makes the
//!      server forget that a television plays the file without sound
//!      (`FUN-012`, `FUN-009`).
//! Example: a file whose sound track says `A_DTS` is read back as `dts`.

mod support;

use std::fs;

use phairdlna_core::catalogue::index::CatalogueIndex;
use support::index::{catalogue_over, index_path, item_titled};
use support::matroska::matroska;
use tempfile::tempdir;

/// The codec of the sound track survives the round trip through the index.
#[test]
fn the_codec_of_the_sound_track_survives_the_round_trip() {
    let directory = tempdir().expect("a temporary directory");
    fs::write(directory.path().join("Nightfall.mkv"), matroska("A_DTS"))
        .expect("the file is written");
    let (_folder, path) = index_path();

    let opened = CatalogueIndex::open(&path).expect("the index opens");
    let mut catalogue = catalogue_over(directory.path());
    opened
        .index
        .store(&mut catalogue)
        .expect("the catalogue is written");

    let loaded = opened
        .index
        .load()
        .expect("the catalogue is read")
        .expect("the index holds a catalogue");
    let film = item_titled(&loaded, "Nightfall.mkv");
    assert_eq!(film.metadata.audio_codec.as_deref(), Some("dts"));
}
