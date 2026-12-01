//! The catalogue of the media the server shares.
//!
//! What: the items and the containers of the catalogue, the metadata of a
//!       media file, and the narrow trait the protocol layer reads them
//!       through.
//! Why: the catalogue owns the filesystem, the indexing and the watching of
//!       the folders (F-08, F-09). The protocol layer must not reach the
//!       filesystem, so it sees the catalogue only through this trait — a door
//!       that is narrow on purpose.
//! Example: `ContentSource::container` returns the container a browse asks
//!       for, or `None` when the server does not know it.

mod builder;
pub mod container;
pub mod identifier;
pub mod identity;
pub mod index;
pub mod library;
pub mod media;
pub mod metadata;
pub mod mime;
pub mod playlist;
pub mod roots;
pub mod scanner;
pub mod sniff;
pub mod subtitle;
pub mod tree;
mod update_id;
pub mod volumes;

pub use builder::BuildOutcome;
pub use container::ContentContainer;
pub use identifier::{is_object_id, object_id, IDENTIFIER_LENGTH};
pub use library::{Catalogue, RootSummary, CONTENT_DIRECTORY_OBJECT_ID, ROOT_OBJECT_ID};
pub use metadata::{MediaMetadata, SubtitleResource};
pub use scanner::{scan, RootSpec, ScanEntry, ScanOptions, ScanOutcome, DEFAULT_MAX_DEPTH};
pub use volumes::{RootChange, RootVolume, VolumeChange, VolumeRegistry, VolumeReport};

/// What kind of thing an item is.
///
/// The catalogue says *what a file is*; the DIDL-Lite document says *what a
/// client calls it*. The mapping between the two lives in the `didl` module
/// (`INT-061`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// A music track.
    MusicTrack,
    /// A film.
    Movie,
    /// A live or streamed video source.
    VideoBroadcast,
    /// A photo.
    Photo,
    /// A folder of the library.
    ///
    /// A folder is not a file, but the ContentDirectory service lists the
    /// children of a folder as items, so the catalogue has to be able to say
    /// "this one is a folder" (`INT-042`).
    Folder,
    /// A playlist of the library.
    ///
    /// A playlist is a container, not a file: the client opens it and sees the
    /// tracks it names, in the order the playlist writes them (`FUN-015`).
    Playlist,
    /// A subtitle sidecar of a media file.
    ///
    /// A sidecar is not browsed on its own: it is an additional resource of the
    /// media file it belongs to (`FUN-016`).
    Subtitle,
    /// A file of a kind the server does not describe further.
    Other,
}

impl MediaKind {
    /// Whether the object of this kind is a container a client opens.
    ///
    /// A folder and a playlist are containers; a file is not (`INT-042`).
    pub fn is_container(self) -> bool {
        matches!(self, MediaKind::Folder | MediaKind::Playlist)
    }

    /// The key the index stores the kind under.
    ///
    /// The key is written down here and not in the index, so that the index
    /// and the catalogue cannot disagree about it (`FUN-009`).
    pub(crate) fn storage_key(self) -> &'static str {
        match self {
            MediaKind::MusicTrack => "music_track",
            MediaKind::Movie => "movie",
            MediaKind::VideoBroadcast => "video_broadcast",
            MediaKind::Photo => "photo",
            MediaKind::Folder => "folder",
            MediaKind::Playlist => "playlist",
            MediaKind::Subtitle => "subtitle",
            MediaKind::Other => "other",
        }
    }

    /// The kind a stored key names.
    ///
    /// A key that this build does not know names a file of an unknown kind: the
    /// catalogue describes it as what it is, and not as something else.
    pub(crate) fn from_storage_key(key: &str) -> MediaKind {
        match key {
            "music_track" => MediaKind::MusicTrack,
            "movie" => MediaKind::Movie,
            "video_broadcast" => MediaKind::VideoBroadcast,
            "photo" => MediaKind::Photo,
            "folder" => MediaKind::Folder,
            "playlist" => MediaKind::Playlist,
            "subtitle" => MediaKind::Subtitle,
            _ => MediaKind::Other,
        }
    }
}

/// One item of the catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentItem {
    /// The opaque identifier of the item.
    pub id: String,
    /// The identifier of the container the item lives in.
    pub parent_id: String,
    /// The name the client shows.
    pub title: String,
    /// What kind of thing the item is.
    pub kind: MediaKind,
    /// The metadata of the file behind the item.
    pub metadata: MediaMetadata,
    /// The number of children, when the item is a folder.
    ///
    /// `None` for a file: a file has no children, and saying so with a number
    /// would suggest a folder the client cannot open.
    pub child_count: Option<u32>,
}

impl ContentItem {
    /// Builds an item without metadata.
    pub fn new(
        id: impl Into<String>,
        parent_id: impl Into<String>,
        title: impl Into<String>,
        kind: MediaKind,
    ) -> Self {
        Self {
            id: id.into(),
            parent_id: parent_id.into(),
            title: title.into(),
            kind,
            metadata: MediaMetadata::default(),
            child_count: None,
        }
    }

    /// Builds an item that is a folder.
    pub fn folder(
        id: impl Into<String>,
        parent_id: impl Into<String>,
        title: impl Into<String>,
        child_count: u32,
    ) -> Self {
        Self {
            id: id.into(),
            parent_id: parent_id.into(),
            title: title.into(),
            kind: MediaKind::Folder,
            metadata: MediaMetadata::default(),
            child_count: Some(child_count),
        }
    }

    /// Builds an item that is a playlist.
    ///
    /// A playlist is a container like a folder, but it keeps the order of its
    /// entries instead of sorting them (`FUN-015`).
    pub fn playlist(
        id: impl Into<String>,
        parent_id: impl Into<String>,
        title: impl Into<String>,
        child_count: u32,
    ) -> Self {
        Self {
            id: id.into(),
            parent_id: parent_id.into(),
            title: title.into(),
            kind: MediaKind::Playlist,
            metadata: MediaMetadata::default(),
            child_count: Some(child_count),
        }
    }

    /// Whether the item is a container the client opens.
    ///
    /// A folder and a playlist are both containers; the protocol layer splits
    /// the children of a container from the items with this answer (`INT-042`).
    pub fn is_container(&self) -> bool {
        matches!(self.kind, MediaKind::Folder | MediaKind::Playlist)
    }

    /// Whether the item matches a search expression.
    ///
    /// Only `dc:title` is searchable today; the comparison ignores the case,
    /// because a client does not know how the title was written down.
    pub fn matches(&self, property: &str, text: &str) -> bool {
        match property {
            "dc:title" => self.title.to_lowercase().contains(&text.to_lowercase()),
            _ => false,
        }
    }
}

/// The read-only view of the catalogue the ContentDirectory service needs.
///
/// The catalogue module owns the implementation (F-08, F-09); this trait is
/// the narrow door it opens for the protocol layer, so that the protocol
/// layer cannot reach the filesystem.
pub trait ContentSource {
    /// The identifier that changes when the catalogue changes.
    fn system_update_id(&self) -> u32;

    /// The container with the given identifier, or `None` when there is none.
    fn container(&self, object_id: &str) -> Option<ContentContainer>;

    /// A slice of the container children with given starting index and count limit.
    ///
    /// Implementations may override this to avoid materializing the full children
    /// list and artwork lookups for unrequested items (`PERF-009`).
    fn container_page(
        &self,
        object_id: &str,
        offset: usize,
        count: usize,
    ) -> Option<ContentContainer> {
        let mut container = self.container(object_id)?;
        let total = container.children.len();
        if container.total.is_some() {
            container.total = Some(total as u32);
        }
        let start = offset.min(total);
        let end = offset.saturating_add(count).min(total);
        container.children = container.children[start..end].to_vec();
        Some(container)
    }

    /// The item with the given identifier, or `None` when there is none.
    ///
    /// A client that reads the metadata of an item asks for it by its own
    /// identifier; the catalogue must therefore be able to answer for an item
    /// and not only for a container (`INT-033`).
    fn item_of(&self, _object_id: &str) -> Option<ContentItem> {
        None
    }

    /// The items of a container whose property contains the given text.
    ///
    /// The catalogue owns the search (F-09); until it exists, the search runs
    /// over the children the container returned.
    fn search(&self, container_id: &str, property: &str, text: &str) -> Vec<ContentItem> {
        // The traversal is iterative and bounded so a malformed catalogue or
        // very large library cannot turn one unauthenticated search into an
        // unbounded allocation (`SEC-060`).
        const MAX_VISITED_CONTAINERS: usize = 10_000;
        const MAX_SEARCH_MATCHES: usize = 10_000;
        const MAX_PENDING_CONTAINERS: usize = 10_000;
        let mut pending = vec![container_id.to_owned()];
        let mut visited = std::collections::HashSet::new();
        let mut matches = Vec::new();
        while let Some(id) = pending.pop() {
            if matches.len() >= MAX_SEARCH_MATCHES {
                return matches;
            }
            if visited.len() >= MAX_VISITED_CONTAINERS || !visited.insert(id.clone()) {
                continue;
            }
            let Some(container) = self.container(&id) else {
                continue;
            };
            for child in container.children {
                collect_search_match(
                    child,
                    property,
                    text,
                    &mut pending,
                    &mut matches,
                    MAX_PENDING_CONTAINERS,
                );
            }
        }
        matches
    }
}

/// Adds a child's container ID to the traversal and retains matching children.
fn collect_search_match(
    child: ContentItem,
    property: &str,
    text: &str,
    pending: &mut Vec<String>,
    matches: &mut Vec<ContentItem>,
    pending_limit: usize,
) {
    if child.is_container() && pending.len() < pending_limit {
        pending.push(child.id.clone());
    }
    if child.matches(property, text) {
        matches.push(child);
    }
}
