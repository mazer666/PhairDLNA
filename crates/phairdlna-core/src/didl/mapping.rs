//! The mapping from the catalogue to the document.
//!
//! What: the translation of the catalogue objects into the objects of the
//!       document — the class of an item, the address of its bytes and the
//!       address of its artwork.
//! Why: the catalogue knows about files and the document knows about clients,
//!       and the two must not be mixed: the catalogue never builds XML and the
//!       document never reaches the filesystem. The mapping is also where the
//!       path stops: the document carries the opaque identifier of a file and
//!       the address of the endpoint that serves it, never the place the file
//!       lives (`INT-062`, `PLT-008`, `SEC-093`).
//! Example: `item_from_catalogue` builds the item of a file with its
//!       resource.

use crate::catalogue::mime::{is_served, is_subtitle_served};
use crate::catalogue::{ContentContainer, ContentItem, MediaKind};
use crate::didl::model::{Container, Item, ObjectClass, Resource};
use crate::didl::policy::ProtocolPolicy;
use crate::didl::uri::{artwork_uri, media_uri};
use crate::didl::value::{format_duration, format_resolution, is_iso_date};

/// The class of a catalogue item (`INT-061`).
///
/// A file the catalogue cannot describe further gets the generic class of the
/// schema; the five named classes are the ones of the requirement. A playlist
/// is a container, and the schema has a class for exactly that (`FUN-015`).
pub fn class_of(kind: MediaKind) -> ObjectClass {
    match kind {
        MediaKind::MusicTrack => ObjectClass::MusicTrack,
        MediaKind::Movie => ObjectClass::Movie,
        MediaKind::VideoBroadcast => ObjectClass::VideoBroadcast,
        MediaKind::Photo => ObjectClass::Photo,
        MediaKind::Folder => ObjectClass::StorageFolder,
        MediaKind::Playlist => ObjectClass::PlaylistContainer,
        MediaKind::Subtitle | MediaKind::Other => ObjectClass::Item,
    }
}

/// Builds the item of a catalogue item.
///
/// The catalogue decides which items carry artwork: the address is built here,
/// from the opaque identifier the catalogue knows (`INT-067`).
pub fn item_from_catalogue(item: &ContentItem, base_url: &str, policy: &ProtocolPolicy) -> Item {
    let metadata = &item.metadata;
    let mut mapped = Item {
        id: item.id.clone(),
        parent_id: item.parent_id.clone(),
        restricted: true,
        class: class_of(item.kind),
        title: item.title.clone(),
        creator: metadata.artist.clone(),
        artist: metadata.artist.clone(),
        album: metadata.album.clone(),
        genre: metadata.genre.clone(),
        track_number: metadata.track_number,
        date: metadata.date.clone().filter(|date| is_iso_date(date)),
        album_art_uri: metadata
            .album_art_id
            .as_ref()
            .map(|id| artwork_uri(base_url, id)),
        resources: Vec::new(),
    };
    if metadata.date.is_none() {
        mapped.date = metadata.modified.and_then(iso_date);
    }
    if let Some(resource) = resource_from_catalogue(item, base_url, policy) {
        mapped.resources.push(resource);
    }
    if let Some(resource) = subtitle_from_catalogue(item, base_url, policy) {
        mapped.resources.push(resource);
    }
    mapped
}

/// Formats filesystem epoch seconds as the ISO 8601 UTC date.
fn iso_date(seconds: u64) -> Option<String> {
    let days = i64::try_from(seconds / 86_400).ok()?;
    let z = days.checked_add(719_468)?;
    let era = z / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// Builds the resource of the subtitle that lies next to a media file.
///
/// The subtitle is an **additional** resource of the same object: the element
/// is additive, and every other attribute of the object stays the same, so a
/// client that does not understand it still plays the film (`FUN-016`).
///
/// The resource is written only when the policy allows it — the capability
/// comes from the profile of the client — and only when the server really
/// serves the format of the file (`FUN-026`, `INT-105`).
fn subtitle_from_catalogue(
    item: &ContentItem,
    base_url: &str,
    policy: &ProtocolPolicy,
) -> Option<Resource> {
    if !policy.subtitles() {
        return None;
    }
    let subtitle = item.metadata.subtitle.as_ref()?;
    if !is_subtitle_served(&subtitle.mime_type) {
        return None;
    }
    let protocol_info = policy
        .with_live_remux(false)
        .protocol_info(&subtitle.mime_type, None)?;
    let mut resource = Resource::new(media_uri(base_url, &subtitle.id), protocol_info);
    resource.size = subtitle.size;
    Some(resource)
}

/// Builds the container of a catalogue container.
pub fn container_from_catalogue(container: &ContentContainer) -> Container {
    Container {
        id: container.id.clone(),
        parent_id: container.parent_id.clone(),
        restricted: true,
        searchable: true,
        class: class_of(container.kind),
        title: container.title.clone(),
        child_count: container.total.unwrap_or(container.children.len() as u32),
        creator: None,
        date: None,
    }
}

/// Builds the container of a catalogue item that is a folder.
///
/// A folder is listed as a container and not as an item: a client opens a
/// folder by its identifier, and the schema says that a folder is a
/// `container` element (`INT-042`).
///
/// A playlist is a container too, and the schema has a class for it
/// (`FUN-015`).
pub fn folder_from_catalogue(item: &ContentItem) -> Container {
    Container {
        id: item.id.clone(),
        parent_id: item.parent_id.clone(),
        restricted: true,
        searchable: true,
        class: class_of(item.kind),
        title: item.title.clone(),
        child_count: item.child_count.unwrap_or(0),
        creator: None,
        date: None,
    }
}

/// Builds the resource of a catalogue item.
///
/// An item whose format the server cannot deliver gets no resource at all:
/// the document must not name a format the server does not serve (`INT-064`).
/// A profile that cannot be written does not take the resource with it: the
/// server claims no profile and the file stays playable (`INT-079`).
fn resource_from_catalogue(
    item: &ContentItem,
    base_url: &str,
    policy: &ProtocolPolicy,
) -> Option<Resource> {
    let metadata = &item.metadata;
    let mime_type = metadata.mime_type.as_ref()?;
    if !is_served(mime_type) {
        return None;
    }
    let live_remux = policy.live_remux()
        && matches!(item.kind, MediaKind::Movie | MediaKind::VideoBroadcast)
        && mime_type == crate::didl::LIVE_REMUX_CONTENT_TYPE;
    let protocol_info = policy
        .with_live_remux(live_remux)
        .protocol_info(mime_type, metadata.dlna_profile.as_deref())?;
    let mut resource = Resource::new(media_uri(base_url, &item.id), protocol_info);
    if !live_remux {
        resource.size = metadata.size;
    }
    resource.duration = metadata.duration.map(format_duration);
    resource.resolution = metadata
        .resolution
        .map(|(width, height)| format_resolution(width, height));
    resource.bitrate = metadata.bitrate;
    resource.sample_frequency = metadata.sample_frequency;
    resource.audio_channels = metadata.audio_channels;
    resource.bits_per_sample = metadata.bits_per_sample;
    Some(resource)
}

#[cfg(test)]
#[path = "mapping/tests.rs"]
mod tests;
