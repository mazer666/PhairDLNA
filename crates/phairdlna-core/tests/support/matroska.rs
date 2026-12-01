//! The builder of a Matroska file for the tests.
//!
//! What: writes the bytes of a Matroska file with a picture track and a sound
//!       track of a given codec.
//! Why: the codec of the sound track decides whether a television plays the
//!      file with sound or without it, and a test needs a file that carries
//!      it. A file of a real film is too big for a test, so the bytes are
//!      written by hand (`FUN-012`).
//! Example: `matroska("A_DTS")` is a file whose sound track says `A_DTS`.

/// The identifier of the segment of a Matroska file.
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
/// The identifier of the element that holds the number of a track.
const ID_TRACK_NUMBER: u32 = 0xD7;
/// The identifier of the element that holds the kind of a track.
const ID_TRACK_TYPE: u32 = 0x83;
/// The identifier of the element that holds the codec of a track.
const ID_CODEC_ID: u32 = 0x86;

/// The kind of a track that carries a picture.
const TRACK_TYPE_VIDEO: u8 = 1;
/// The kind of a track that carries sound.
const TRACK_TYPE_AUDIO: u8 = 2;

/// A Matroska file with a picture track and a sound track of the given codec.
///
/// The sound track is the second one: the first track of a file is the
/// picture, and a reader must not mistake it for a sound track.
pub fn matroska(audio_codec: &str) -> Vec<u8> {
    let video = [
        element(ID_TRACK_NUMBER, &[0x01]),
        element(ID_TRACK_TYPE, &[TRACK_TYPE_VIDEO]),
        element(ID_CODEC_ID, b"V_MPEG4/ISO/AVC"),
    ]
    .concat();
    let audio = [
        element(ID_TRACK_NUMBER, &[0x02]),
        element(ID_TRACK_TYPE, &[TRACK_TYPE_AUDIO]),
        element(ID_CODEC_ID, audio_codec.as_bytes()),
    ]
    .concat();
    let tracks = element(
        ID_TRACKS,
        &[
            element(ID_TRACK_ENTRY, &video),
            element(ID_TRACK_ENTRY, &audio),
        ]
        .concat(),
    );
    let info = element(
        ID_INFO,
        &[
            element(ID_TIMECODE_SCALE, &1_000_000u32.to_be_bytes()),
            element(ID_DURATION, &6000.0f64.to_be_bytes()),
        ]
        .concat(),
    );
    let segment = element(ID_SEGMENT, &[info, tracks].concat());
    [element(0x1A45DFA3, &[0x42, 0x82, 0x84, 0x77]), segment].concat()
}

/// A Matroska file with a picture track and without a sound track.
pub fn matroska_without_sound() -> Vec<u8> {
    let video = [
        element(ID_TRACK_NUMBER, &[0x01]),
        element(ID_TRACK_TYPE, &[TRACK_TYPE_VIDEO]),
        element(ID_CODEC_ID, b"V_MPEG4/ISO/AVC"),
    ]
    .concat();
    let tracks = element(ID_TRACKS, &element(ID_TRACK_ENTRY, &video));
    let info = element(
        ID_INFO,
        &[
            element(ID_TIMECODE_SCALE, &1_000_000u32.to_be_bytes()),
            element(ID_DURATION, &6000.0f64.to_be_bytes()),
        ]
        .concat(),
    );
    element(ID_SEGMENT, &[info, tracks].concat())
}

/// The bytes of an element: its identifier, its size and its content.
fn element(id: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = identifier(id);
    bytes.extend(size(payload.len() as u64));
    bytes.extend_from_slice(payload);
    bytes
}

/// The bytes of the identifier of an element.
///
/// The identifier of Matroska carries its own length: the number of its
/// leading zero bits says how many bytes it uses.
fn identifier(id: u32) -> Vec<u8> {
    let bytes = id.to_be_bytes();
    let start = bytes.iter().position(|byte| *byte != 0).unwrap_or(3);
    bytes[start..].to_vec()
}

/// The bytes of the size of an element.
///
/// The size is a variable-length number: the first byte carries the marker of
/// its width, and the number follows it.
fn size(value: u64) -> Vec<u8> {
    for width in 1..=8u32 {
        let limit = (1u64 << (7 * width)) - 1;
        // The value that fills every bit of the width is reserved for the
        // sizes the writer does not know.
        if value < limit - 1 {
            let mut bytes = Vec::new();
            for index in (0..width).rev() {
                bytes.push(((value >> (8 * index)) & 0xff) as u8);
            }
            bytes[0] |= 0x80 >> (width - 1);
            return bytes;
        }
    }
    Vec::new()
}
