use super::{class_of, container_from_catalogue, item_from_catalogue};
use crate::catalogue::{ContentContainer, ContentItem, MediaKind, MediaMetadata};
use crate::didl::model::ObjectClass;
use crate::didl::policy::ProtocolPolicy;
use std::time::Duration;

/// The five kinds of the catalogue get their class (`INT-061`).
#[test]
fn the_kinds_get_their_class() {
    assert_eq!(class_of(MediaKind::MusicTrack), ObjectClass::MusicTrack);
    assert_eq!(class_of(MediaKind::Movie), ObjectClass::Movie);
    assert_eq!(
        class_of(MediaKind::VideoBroadcast),
        ObjectClass::VideoBroadcast
    );
    assert_eq!(class_of(MediaKind::Photo), ObjectClass::Photo);
    assert_eq!(class_of(MediaKind::Other), ObjectClass::Item);
}

/// An item of a served format carries a resource that names the format
/// (`INT-064`).
#[test]
fn an_item_of_a_served_format_carries_a_resource() {
    let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    item.metadata = MediaMetadata {
        mime_type: Some("audio/mpeg".to_owned()),
        size: Some(7_340_032),
        ..MediaMetadata::default()
    };
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert_eq!(mapped.resources.len(), 1);
    assert_eq!(
        mapped.resources[0].protocol_info.as_string(),
        "http-get:*:audio/mpeg:*"
    );
    assert_eq!(
        mapped.resources[0].uri,
        "http://192.168.1.20:8200/media/a3f1"
    );
}

/// An item of a format the server cannot deliver carries no resource.
#[test]
fn an_item_of_an_unserved_format_carries_no_resource() {
    let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    item.metadata = MediaMetadata {
        mime_type: Some("video/x-unregistered".to_owned()),
        ..MediaMetadata::default()
    };
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert!(mapped.resources.is_empty());
}

/// An item without a known format carries no resource either.
#[test]
fn an_item_without_a_format_carries_no_resource() {
    let item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert!(mapped.resources.is_empty());
}

/// A date the server cannot read is left out rather than guessed
/// (`INT-068`).
#[test]
fn an_unreadable_date_is_left_out() {
    let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    item.metadata.date = Some("28.05.2024".to_owned());
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert!(mapped.date.is_none());

    item.metadata.date = Some("2024-05-28T02:28:47".to_owned());
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert_eq!(mapped.date.as_deref(), Some("2024-05-28T02:28:47"));
}

/// The artist is written under both names (`INT-076`).
#[test]
fn the_artist_is_written_under_both_names() {
    let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    item.metadata.artist = Some("Nightfall Orchestra".to_owned());
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert_eq!(mapped.artist.as_deref(), Some("Nightfall Orchestra"));
    assert_eq!(mapped.creator.as_deref(), Some("Nightfall Orchestra"));
}

/// A profile that cannot be written does not take the resource with it:
/// the server claims no profile and the file stays playable (`INT-079`).
#[test]
fn an_unwritable_profile_keeps_the_resource() {
    let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    item.metadata = MediaMetadata {
        mime_type: Some("audio/mpeg".to_owned()),
        dlna_profile: Some("a:b".to_owned()),
        ..MediaMetadata::default()
    };
    let policy = crate::didl::policy::ProtocolPolicy::dlna(false, crate::didl::DlnaFlags::NONE);
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &policy);
    assert_eq!(mapped.resources.len(), 1);
    let entry = mapped.resources[0].protocol_info.as_string();
    assert!(!entry.contains("DLNA.ORG_PN"));
    assert_eq!(entry.split(':').count(), 4);
}

/// The bitrate is carried in bytes per second, the unit of `INT-074`.
#[test]
fn the_bitrate_is_carried_in_bytes_per_second() {
    let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::MusicTrack);
    item.metadata = MediaMetadata {
        mime_type: Some("audio/mpeg".to_owned()),
        bitrate: Some(31_744),
        ..MediaMetadata::default()
    };
    let mapped = item_from_catalogue(&item, "http://192.168.1.20:8200", &ProtocolPolicy::plain());
    assert_eq!(mapped.resources[0].bitrate, Some(31_744));
}

#[test]
fn matroska_item_advertises_size_duration_and_bitrate() {
    let mut item = ContentItem::new("film", "1", "Film", MediaKind::Movie);
    item.metadata = MediaMetadata {
        mime_type: Some("video/x-matroska".to_owned()),
        size: Some(9_000_000),
        duration: Some(Duration::from_secs(300)),
        bitrate: Some(30_000),
        ..MediaMetadata::default()
    };
    let mapped = item_from_catalogue(&item, "http://127.0.0.1:8200", &ProtocolPolicy::plain());
    let xml = crate::didl::DidlDocument::with_items(vec![mapped]).to_xml();
    assert!(xml.contains("protocolInfo=\"http-get:*:video/x-matroska:*\""));
    assert!(xml.contains("size=\"9000000\""));
    assert!(xml.contains("duration=\"0:05:00.000\""));
    assert!(xml.contains("bitrate=\"30000\""));
}

#[test]
fn external_subtitle_uses_caption_extension_and_modified_date_is_iso() {
    let mut item = ContentItem::new("film", "1", "Film", MediaKind::Movie);
    item.metadata.modified = Some(1_716_854_400);
    item.metadata.subtitle = Some(crate::catalogue::SubtitleResource {
        id: "caption".to_owned(),
        mime_type: "text/vtt".to_owned(),
        charset: "utf-8".to_owned(),
        size: Some(12),
    });
    let policy = ProtocolPolicy::dlna(true, crate::didl::DlnaFlags::NONE);
    let mapped = item_from_catalogue(&item, "http://127.0.0.1:8200", &policy);
    let xml = crate::didl::DidlDocument::with_items(vec![mapped]).to_xml();
    assert!(xml.contains("<dc:date>2024-05-28</dc:date>"));
    assert!(
        xml.contains("<sec:CaptionInfoEx xmlns:sec=\"http://www.sec.co.kr/\""),
        "{xml}"
    );
    assert!(xml.contains("sec:uri=\"http://127.0.0.1:8200/media/caption\""));
}

/// A container carries the number of children it holds (`INT-060`).
#[test]
fn a_container_carries_its_child_count() {
    let container = ContentContainer {
        id: "1".to_owned(),
        parent_id: "0".to_owned(),
        title: "Music".to_owned(),
        kind: MediaKind::Folder,
        update_id: 3,
        children: Vec::new(),
        total: Some(12),
    };
    let mapped = container_from_catalogue(&container);
    assert_eq!(mapped.child_count, 12);
    assert_eq!(mapped.class, ObjectClass::StorageFolder);
}

/// A container whose count cannot be computed carries the number of
/// children the catalogue returned.
#[test]
fn an_uncountable_container_carries_what_it_knows() {
    let container = ContentContainer {
        id: "1".to_owned(),
        parent_id: "0".to_owned(),
        title: "Music".to_owned(),
        kind: MediaKind::Folder,
        update_id: 3,
        children: vec![ContentItem::new("2", "1", "One", MediaKind::Photo)],
        total: None,
    };
    assert_eq!(container_from_catalogue(&container).child_count, 1);
}
