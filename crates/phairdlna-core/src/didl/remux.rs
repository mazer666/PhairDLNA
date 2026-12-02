//! The rule that decides whether a file is remuxed before it is delivered.
//!
//! What: the one rule that answers "is this file handed to the transcoder?",
//!       together with the two facts it needs: the codec of the sound track
//!       and the kind of the item.
//! Why: the document and the delivery must agree. A client that reads a
//!      `res` element and then fetches the file must get what the element
//!      promised — a file that is remuxed cannot be seeked in, and a file that
//!      is not remuxed keeps its byte ranges (`INT-078`). Two rules would drift
//!      apart, so there is one, and both sides call it (`F-07`, `FUN-012`).
//! Example: `should_remux_item` answers for one item of the catalogue.
//!
//! **The rule.** A file is remuxed when the user asked for a transcoder, when
//! the file is a Matroska video, and when the sound of the file is one the
//! client cannot decode on its own. A codec the server knows to be harmless —
//! AAC, AC-3, Enhanced AC-3, MPEG Layer III — keeps the file as it is, so
//! that the client keeps its seeking. A codec the server does not know is
//! treated like an unknown one: the file is only remuxed for a client whose
//! profile the server knows, because such a client asked for the careful
//! path.

use crate::catalogue::{ContentItem, MediaKind};
use crate::didl::protocol_info::REMUX_SOURCE_CONTENT_TYPE;
use crate::media::{AUDIO_AAC, AUDIO_AC3, AUDIO_DTS, AUDIO_EAC3, AUDIO_MP3, AUDIO_TRUEHD};

/// The audio codecs that a television plays without a remux.
///
/// The list is the short one: the codecs that the great majority of the
/// televisions decode from a Matroska file. A file with such a sound keeps its
/// byte ranges and its seeking.
const DIRECT_PLAY_AUDIO_CODECS: [&str; 4] = [AUDIO_AAC, AUDIO_AC3, AUDIO_EAC3, AUDIO_MP3];

/// The audio codecs that no television decodes on its own.
///
/// DTS and TrueHD are the two codecs that a television plays silently: the
/// picture arrives, the sound does not.
const REMUX_AUDIO_CODECS: [&str; 2] = [AUDIO_DTS, AUDIO_TRUEHD];

/// Whether the item is a file the transcoder may be asked to handle.
///
/// Only a Matroska video is remuxed: the transcoder is asked for the sound of
/// a video file, and a playlist, a picture or a song is not one (`FUN-012`).
pub fn remuxable_item(item: &ContentItem) -> bool {
    matches!(item.kind, MediaKind::Movie | MediaKind::VideoBroadcast)
        && item.metadata.mime_type.as_deref() == Some(REMUX_SOURCE_CONTENT_TYPE)
}

/// Whether the file of the item is handed to the transcoder.
///
/// The three answers are the three gates:
///
/// 1. The user asked for a transcoder. A server without a transcoder never
///    starts one (`FUN-012`).
/// 2. The item is a Matroska video — see [`remuxable_item`].
/// 3. The sound of the file is one the client cannot play on its own.
///
/// A file whose sound the server knows to be harmless is never remuxed, so
/// that the client keeps its seeking. A file whose sound the server does not
/// know is remuxed only for a client whose profile the server knows: such a
/// client is known to have trouble with the sound, and the careful path is
/// the one that plays.
///
/// The two codecs that no television decodes on its own — DTS and TrueHD — are
/// remuxed for every client. The picture of such a file arrives everywhere,
/// and only the sound is missing; the price of the sound is the seeking of
/// the file.
pub fn should_remux_item(
    transcode_enabled: bool,
    item: &ContentItem,
    profile_matches: bool,
) -> bool {
    if !transcode_enabled || !remuxable_item(item) {
        return false;
    }
    let codec = item.metadata.audio_codec.as_deref();
    if is_remux_codec(codec) {
        return true;
    }
    profile_matches && !is_direct_play_codec(codec)
}

/// Whether the codec is one that a television cannot decode on its own.
pub fn is_remux_codec(codec: Option<&str>) -> bool {
    codec.is_some_and(|codec| REMUX_AUDIO_CODECS.contains(&codec))
}

/// Whether the codec is one that a television decodes on its own.
///
/// A codec the server does not know is not one it can promise: the answer is
/// `false`, and the caller decides what to do with the file it knows nothing
/// about.
pub fn is_direct_play_codec(codec: Option<&str>) -> bool {
    codec.is_some_and(|codec| DIRECT_PLAY_AUDIO_CODECS.contains(&codec))
}

#[cfg(test)]
mod tests {
    use super::{remuxable_item, should_remux_item};
    use crate::catalogue::{ContentItem, MediaKind};

    /// A Matroska film with the given sound.
    fn film(codec: Option<&str>) -> ContentItem {
        let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::Movie);
        item.metadata.mime_type = Some("video/x-matroska".to_owned());
        item.metadata.audio_codec = codec.map(|codec| codec.to_owned());
        item
    }

    /// A file with DTS is remuxed when the user asked for a transcoder.
    #[test]
    fn a_file_with_dts_is_remuxed() {
        assert!(should_remux_item(true, &film(Some("dts")), true));
    }

    /// A file with TrueHD is remuxed as well: it is the other silent codec.
    #[test]
    fn a_file_with_truehd_is_remuxed() {
        assert!(should_remux_item(true, &film(Some("truehd")), true));
    }

    /// A file the client plays on its own keeps its seeking.
    #[test]
    fn a_file_with_a_playable_codec_is_not_remuxed() {
        for codec in ["aac", "ac3", "eac3", "mp3"] {
            assert!(
                !should_remux_item(true, &film(Some(codec)), true),
                "{codec} must stay on direct play"
            );
        }
    }

    /// A server without a transcoder never starts one.
    #[test]
    fn a_server_without_a_transcoder_never_remuxes() {
        assert!(!should_remux_item(false, &film(Some("dts")), true));
        assert!(!should_remux_item(false, &film(None), true));
    }

    /// A file whose sound the server does not know is remuxed for a client
    /// whose profile the server knows, and for no other client.
    #[test]
    fn an_unknown_codec_is_remuxed_for_a_known_client_only() {
        assert!(should_remux_item(true, &film(None), true));
        assert!(!should_remux_item(true, &film(None), false));
        assert!(should_remux_item(true, &film(Some("opus")), true));
        assert!(!should_remux_item(true, &film(Some("opus")), false));
    }

    /// A playlist is never remuxed, however it is named.
    #[test]
    fn a_playlist_is_never_remuxed() {
        let mut playlist = ContentItem::new("list", "1", "List", MediaKind::Playlist);
        playlist.metadata.mime_type = Some("video/x-matroska".to_owned());
        playlist.metadata.audio_codec = Some("dts".to_owned());
        assert!(!remuxable_item(&playlist));
        assert!(!should_remux_item(true, &playlist, true));
    }

    /// A file that is not Matroska is never remuxed.
    #[test]
    fn a_file_that_is_not_matroska_is_never_remuxed() {
        let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::Movie);
        item.metadata.mime_type = Some("video/mp4".to_owned());
        item.metadata.audio_codec = Some("dts".to_owned());
        assert!(!remuxable_item(&item));
        assert!(!should_remux_item(true, &item, true));
    }
}
