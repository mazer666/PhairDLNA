//! The probe of the sound track of a Matroska file (FUN-012, F-07).
//!
//! What: builds Matroska files by hand and checks what the probe reads out of
//!       them — the length of the film and the codec of its sound track.
//! Why: a television plays the picture of a Matroska file but keeps the sound
//!      silent when the file carries DTS or TrueHD. The server can only offer
//!      the file to the transcoder when it knows the codec, and the codec comes
//!      from the file itself (`FUN-012`).
//! Example: a file whose sound track says `A_DTS` probes as the codec `dts`.

mod support;

use std::path::Path;

use phairdlna_core::media::probe_file;
use support::matroska::{matroska, matroska_without_sound};

/// Writes the bytes into a file of the test and probes it.
fn probe(bytes: &[u8]) -> Option<phairdlna_core::media::ProbedMetadata> {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let path = directory.path().join("film.mkv");
    std::fs::write(&path, bytes).expect("the file is written");
    probe_file(Path::new(&path))
}

/// The sound track of a file with DTS is read as the codec `dts`.
#[test]
fn a_file_with_dts_names_its_codec() {
    let probed = probe(&matroska("A_DTS")).expect("the file is probed");
    assert_eq!(probed.audio_codec.as_deref(), Some("dts"));
    assert_eq!(probed.duration.unwrap().as_secs(), 6);
}

/// A file with Dolby TrueHD names the codec `truehd`.
#[test]
fn a_file_with_truehd_names_its_codec() {
    let probed = probe(&matroska("A_TRUEHD")).expect("the file is probed");
    assert_eq!(probed.audio_codec.as_deref(), Some("truehd"));
}

/// A file with AAC names the codec `aac`.
#[test]
fn a_file_with_aac_names_its_codec() {
    let probed = probe(&matroska("A_AAC")).expect("the file is probed");
    assert_eq!(probed.audio_codec.as_deref(), Some("aac"));
}

/// A codec the server does not know leaves the field empty: the catalogue then
/// says that it does not know the codec instead of guessing one.
#[test]
fn an_unknown_codec_is_not_guessed() {
    let probed = probe(&matroska("A_SOMETHING")).expect("the file is probed");
    assert_eq!(probed.audio_codec, None);
}

/// A file without a sound track has no codec of a sound track.
#[test]
fn a_file_without_sound_has_no_codec() {
    let probed = probe(&matroska_without_sound()).expect("the file is probed");
    assert_eq!(probed.audio_codec, None);
}

/// A file that is cut short tells what it can and nothing more.
#[test]
fn a_file_that_is_cut_short_is_read_as_far_as_it_goes() {
    let bytes = matroska("A_DTS");
    let probed = probe(&bytes[..bytes.len() / 2]).expect("the file is probed");
    assert_eq!(probed.audio_codec, None);
}
