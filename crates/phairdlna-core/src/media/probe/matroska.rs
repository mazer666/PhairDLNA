//! The reader of the Matroska container.
//!
//! What: reads the header of a Matroska file — the length of the segment and
//!       the codec of its audio track — out of a bounded window of bytes.
//! Why: a television shows the length of a film and plays its sound. The
//!      server must therefore know the codec of the audio track: a client that
//!      cannot decode it plays the film without sound, and the server can only
//!      help such a client when it knows the codec (`FUN-012`, `F-07`).
//!      The reader never starts a program and never reads the whole file — it
//!      walks the elements of the header and stops at the first cluster
//!      (`SEC-007`).
//! Example: `read` answers the length and the audio codec of a file.
//!
//! **The tree.** A Matroska file is a tree of EBML elements. Every element
//! carries an identifier and a size, and the size says where the next element
//! begins. The reader walks the two branches it needs: `Segment` → `Info` for
//! the length, and `Segment` → `Tracks` → `TrackEntry` for the codec. Every
//! other element is skipped by its size, so a file with a thousand clusters
//! costs the same as a file with two.

#[path = "matroska/ebml.rs"]
mod ebml;

use ebml::{element_at, float_value, unsigned, Children, Element};

/// The identifier of the segment, the element that holds the whole file.
const ID_SEGMENT: u32 = 0x1853_8067;
/// The identifier of the element that holds the length of the segment.
const ID_INFO: u32 = 0x1549_A966;
/// The identifier of the element that holds the scale of the timestamps.
const ID_TIMECODE_SCALE: u32 = 0x002A_D7B1;
/// The identifier of the element that holds the length of the segment.
const ID_DURATION: u32 = 0x4489;
/// The identifier of the element that holds the tracks.
const ID_TRACKS: u32 = 0x1654_AE6B;
/// The identifier of the element that holds one track.
const ID_TRACK_ENTRY: u32 = 0xAE;
/// The identifier of the element that holds the kind of a track.
const ID_TRACK_TYPE: u32 = 0x83;
/// The identifier of the element that holds the codec of a track.
const ID_CODEC_ID: u32 = 0x86;

/// The kind of a track that carries sound.
const TRACK_TYPE_AUDIO: u64 = 2;

/// The name the catalogue stores for a track with DTS audio.
pub const AUDIO_DTS: &str = "dts";
/// The name the catalogue stores for a track with Dolby TrueHD audio.
pub const AUDIO_TRUEHD: &str = "truehd";
/// The name the catalogue stores for a track with AC-3 audio.
pub const AUDIO_AC3: &str = "ac3";
/// The name the catalogue stores for a track with Enhanced AC-3 audio.
pub const AUDIO_EAC3: &str = "eac3";
/// The name the catalogue stores for a track with AAC audio.
pub const AUDIO_AAC: &str = "aac";
/// The name the catalogue stores for a track with MPEG Layer III audio.
pub const AUDIO_MP3: &str = "mp3";

/// What the header of a Matroska file says.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatroskaInfo {
    /// The length of the film in seconds.
    pub duration_seconds: Option<f64>,
    /// The codec of the audio track, when the file carries one.
    pub audio_codec: Option<String>,
}

/// Reads the header of a Matroska file out of a bounded window of bytes.
///
/// The window is the beginning of the file; everything the reader does not
/// understand is skipped by its size, and a file that is cut short simply
/// answers less (`SEC-007`).
pub fn read(bytes: &[u8]) -> MatroskaInfo {
    let mut info = MatroskaInfo::default();
    let Some(segment) = segment_of(bytes) else {
        return info;
    };
    for element in Children::of(bytes, &segment) {
        match element.id {
            ID_INFO => read_info(bytes, &element, &mut info),
            ID_TRACKS => read_tracks(bytes, &element, &mut info),
            _ => {}
        }
        if info.duration_seconds.is_some() && info.audio_codec.is_some() {
            break;
        }
    }
    info
}

/// Finds the segment of the file.
///
/// The segment is normally the second element of the file, after the EBML
/// header. A file that starts with something else is searched for the
/// identifier of the segment, so that a damaged header does not cost the
/// reader the rest of the file.
fn segment_of(bytes: &[u8]) -> Option<Element> {
    let whole = Element {
        id: ID_SEGMENT,
        start: 0,
        end: bytes.len(),
    };
    let found = Children::of(bytes, &whole).find(|element| element.id == ID_SEGMENT);
    found.or_else(|| search_segment(bytes))
}

/// Searches the file for the identifier of the segment.
fn search_segment(bytes: &[u8]) -> Option<Element> {
    let encoded = ID_SEGMENT.to_be_bytes();
    let offset = bytes
        .windows(encoded.len())
        .position(|window| window == encoded)?;
    element_at(bytes, offset)
}

/// Reads the length of the segment.
fn read_info(bytes: &[u8], info: &Element, out: &mut MatroskaInfo) {
    let mut scale = 1_000_000u64;
    let mut duration = None;
    for element in Children::of(bytes, info) {
        match element.id {
            ID_TIMECODE_SCALE => {
                scale = unsigned(&bytes[element.start..element.end]).unwrap_or(scale);
            }
            ID_DURATION => duration = float_value(&bytes[element.start..element.end]),
            _ => {}
        }
    }
    out.duration_seconds = duration.map(|value| value * scale as f64 / 1_000_000_000.0);
}

/// Reads the codec of the audio track of the file.
///
/// The first audio track wins: a file with one German and one English track
/// carries the same codec in both, and the server does not pick a language.
fn read_tracks(bytes: &[u8], tracks: &Element, out: &mut MatroskaInfo) {
    for entry in Children::of(bytes, tracks) {
        if entry.id != ID_TRACK_ENTRY {
            continue;
        }
        if let Some(codec) = audio_codec_of(bytes, &entry) {
            out.audio_codec = Some(codec.to_owned());
            return;
        }
    }
}

/// The codec of a track, when the track carries sound.
fn audio_codec_of(bytes: &[u8], entry: &Element) -> Option<&'static str> {
    let mut track_type = None;
    let mut codec_id = None;
    for element in Children::of(bytes, entry) {
        match element.id {
            ID_TRACK_TYPE => track_type = unsigned(&bytes[element.start..element.end]),
            ID_CODEC_ID => codec_id = Some(codec_text(&bytes[element.start..element.end])),
            _ => {}
        }
    }
    let codec_id = codec_id?;
    let codec = codec_name(codec_id)?;
    match track_type {
        Some(TRACK_TYPE_AUDIO) => Some(codec),
        // A track that does not say what it is is a sound track when its codec
        // names one: the identifier of Matroska starts with `A_` for sound.
        None if codec_id.starts_with("A_") => Some(codec),
        _ => None,
    }
}

/// The name the catalogue stores for the codec of a track.
///
/// The identifiers are the ones of the specification of Matroska; the name is
/// the short one the catalogue and the delivery rules speak. A codec the
/// server does not know has no name: the catalogue then says that it does not
/// know the codec, and the delivery rules treat the file as unknown.
fn codec_name(codec_id: &str) -> Option<&'static str> {
    let id = codec_id.trim();
    if id.starts_with("A_DTS") {
        return Some(AUDIO_DTS);
    }
    if id.starts_with("A_TRUEHD") {
        return Some(AUDIO_TRUEHD);
    }
    if id.starts_with("A_EAC3") {
        return Some(AUDIO_EAC3);
    }
    if id.starts_with("A_AC3") {
        return Some(AUDIO_AC3);
    }
    if id.starts_with("A_AAC") {
        return Some(AUDIO_AAC);
    }
    if id.starts_with("A_MPEG/L3") {
        return Some(AUDIO_MP3);
    }
    None
}

/// The text of the codec of a track.
fn codec_text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes)
        .unwrap_or_default()
        .trim_end_matches('\0')
        .trim()
}
