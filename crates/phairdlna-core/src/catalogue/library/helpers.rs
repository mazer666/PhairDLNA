//! Helper functions for catalogue ordering and volume tracking.

use std::path::PathBuf;

use crate::catalogue::container::ContentContainer;
use crate::catalogue::{ContentItem, MediaKind};
use crate::platform::VolumeId;

use super::super::volumes::VolumeRegistry;
use super::ContainerNode;

/// Builds a `ContentContainer` slice from a `ContainerNode` without cloning the full children list.
pub fn container_from_slice<F>(
    node: &ContainerNode,
    offset: usize,
    count: usize,
    mut artwork_lookup: F,
) -> ContentContainer
where
    F: FnMut(&str) -> Option<String>,
{
    let total = node.children.len();
    let start = offset.min(total);
    let end = offset.saturating_add(count).min(total);
    let mut slice = node.children[start..end].to_vec();
    for child in &mut slice {
        if let Some(artwork) = artwork_lookup(&child.id) {
            child.metadata.album_art_id = Some(artwork);
        }
    }
    ContentContainer {
        id: node.id.clone(),
        parent_id: node.parent_id.clone(),
        title: node.title.clone(),
        kind: node.kind,
        update_id: node.update_id,
        children: slice,
        total: Some(total as u32),
    }
}

/// Orders the children of a container: the folders first, then the files.
///
/// A playlist is a container like a folder and is listed with them. The
/// children of a playlist are not sorted: they keep the order of the playlist
/// (`FUN-015`).
pub fn sort_children(children: &mut [ContentItem]) {
    children.sort_by(|left, right| {
        let rank = |item: &ContentItem| match item.kind {
            MediaKind::Folder | MediaKind::Playlist => 0,
            _ => 1,
        };
        rank(left)
            .cmp(&rank(right))
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
}

/// The paths of the roots that live on a volume.
///
/// A platform that reports volumes knows which root is on which volume; the
/// portable adapter does not, and then every root shares the one identity
/// (`PLT-005`, `PLT-011`).
pub fn roots_of_volume(registry: &VolumeRegistry, volume: &VolumeId) -> Vec<PathBuf> {
    registry
        .roots()
        .iter()
        .filter(|root| &root.identity == volume)
        .map(|root| root.path.clone())
        .collect()
}
