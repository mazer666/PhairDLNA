//! Metadata structures for catalogue media items.
//!
//! What: MediaMetadata and SubtitleResource definitions.
//! Why: Keeps catalogue item metadata modular and types small.

use std::time::Duration;

/// A subtitle that lies next to a media file.
///
/// The sidecar is an **additional resource** of the media object, not an item
/// of its own: the client that plays the film asks for the subtitle by the
/// identifier that is written here (`FUN-016`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleResource {
    /// The opaque identifier of the subtitle file.
    pub id: String,
    /// The MIME type the server sends for the file.
    pub mime_type: String,
    /// The character set the file is written in.
    pub charset: String,
    /// The size of the file in bytes.
    pub size: Option<u64>,
}

/// The metadata of a media file.
///
/// Every field is optional: a file that carries no tag, no duration or no
/// artwork is still described, only with less in the description (`INT-063`,
/// `INT-069`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaMetadata {
    /// The MIME type the HTTP layer sends for the file.
    pub mime_type: Option<String>,
    /// The size of the file in bytes.
    pub size: Option<u64>,
    /// The moment the file was last changed, in seconds since the epoch.
    ///
    /// The moment is the one of the filesystem, and it is what the index
    /// compares to know whether a file changed (`PERF-003`, `FUN-009`).
    pub modified: Option<u64>,
    /// The running time of the media.
    pub duration: Option<Duration>,
    /// The pixel dimensions of an image.
    pub resolution: Option<(u32, u32)>,
    /// The bitrate in bytes per second, as the schema defines it (`INT-074`).
    pub bitrate: Option<u32>,
    /// The sample rate of an audio file in Hz.
    pub sample_frequency: Option<u32>,
    /// The number of channels of an audio file.
    pub audio_channels: Option<u16>,
    /// The number of bits per sample of an audio file.
    pub bits_per_sample: Option<u16>,
    /// The codec of the audio track of a video file, when the container names one.
    ///
    /// The name is the short one the delivery rules speak (`dts`, `truehd`,
    /// `ac3`, `eac3`, `aac`, `mp3`); a file whose container does not name its
    /// codec leaves the field empty, and the server then says that it does not
    /// know the codec instead of guessing (`FUN-012`, `F-07`).
    pub audio_codec: Option<String>,
    /// The artist, from the tags of the file.
    pub artist: Option<String>,
    /// The album, from the tags of the file.
    pub album: Option<String>,
    /// The genre, from the tags of the file.
    pub genre: Option<String>,
    /// The track number, from the tags of the file.
    pub track_number: Option<u32>,
    /// The modification date, as an ISO 8601 date or date-time (`INT-068`).
    pub date: Option<String>,
    /// The opaque identifier of the artwork of the album, if there is one.
    ///
    /// The identifier, not a URL: the address of the artwork is built from the
    /// base URL of the server, so that a tag file cannot make the client
    /// fetch a third-party address (`INT-067`).
    pub album_art_id: Option<String>,
    /// The DLNA media format profile the file conforms to, if it is known.
    ///
    /// The profile is only claimed when the content really conforms to it
    /// (`INT-079`); until the conformance rules exist, the catalogue leaves
    /// this empty and the server stays in the plain mode.
    pub dlna_profile: Option<String>,
    /// The subtitle that lies next to the file, when there is one.
    ///
    /// The pairing happens while the root is scanned, so that a browse opens no
    /// additional file and reads no additional folder (`FUN-016`, `PERF-008`).
    pub subtitle: Option<SubtitleResource>,
    /// The character set the file is written in, when the file is a text.
    ///
    /// The answer states it, so that a client reads the bytes the way they are
    /// written (`FUN-027`).
    pub charset: Option<String>,
}
