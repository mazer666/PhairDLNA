//! Content container representation and child slice paging.
//!
//! What: ContentContainer struct and page slicing helper.
//! Why: Keeps container definitions modular and under line budgets.

use super::ContentItem;

/// A container of the catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentContainer {
    /// The opaque identifier of the container.
    pub id: String,
    /// The identifier of the container this one lives in.
    pub parent_id: String,
    /// The name the client shows.
    pub title: String,
    /// What kind of container this is.
    ///
    /// A playlist is a container like a folder, and the document tells the two
    /// apart by their class (`FUN-015`).
    pub kind: super::MediaKind,
    /// The identifier that changes when the content of the container changes.
    pub update_id: u32,
    /// The children of the container, in the order the catalogue returns them.
    pub children: Vec<ContentItem>,
    /// The total number of children, or `None` when it cannot be computed.
    pub total: Option<u32>,
}
