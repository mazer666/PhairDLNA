mod support;

use std::time::Instant;

use phairdlna_core::catalogue::{ContentItem, ContentSource, MediaKind, MediaMetadata};
use phairdlna_core::upnp::Dispatcher;
use support::{browse_request, element_text};

struct MockSource {
    items: Vec<ContentItem>,
    system_update_id: u32,
}

impl MockSource {
    fn new(count: usize) -> Self {
        let items: Vec<ContentItem> = (0..count)
            .map(|i| {
                let mut item = ContentItem::new(
                    format!("item_{i}"),
                    "0",
                    format!("Track {i:05}"),
                    MediaKind::MusicTrack,
                );
                item.metadata = MediaMetadata {
                    album_art_id: Some(format!("art_{i}")),
                    ..MediaMetadata::default()
                };
                item
            })
            .collect();
        Self {
            items,
            system_update_id: 1,
        }
    }
}

impl ContentSource for MockSource {
    fn system_update_id(&self) -> u32 {
        self.system_update_id
    }

    fn container(&self, object_id: &str) -> Option<phairdlna_core::catalogue::ContentContainer> {
        if object_id != "0" {
            return None;
        }
        Some(phairdlna_core::catalogue::ContentContainer {
            id: "0".to_string(),
            parent_id: "-1".to_string(),
            title: "Large Root".to_string(),
            kind: MediaKind::Folder,
            update_id: 1,
            children: self.items.clone(),
            total: Some(self.items.len() as u32),
        })
    }

    fn container_page(
        &self,
        object_id: &str,
        offset: usize,
        count: usize,
    ) -> Option<phairdlna_core::catalogue::ContentContainer> {
        if object_id != "0" {
            return None;
        }
        let total = self.items.len();
        let start = offset.min(total);
        let end = offset.saturating_add(count).min(total);
        Some(phairdlna_core::catalogue::ContentContainer {
            id: "0".to_string(),
            parent_id: "-1".to_string(),
            title: "Large Root".to_string(),
            kind: MediaKind::Folder,
            update_id: 1,
            children: self.items[start..end].to_vec(),
            total: Some(total as u32),
        })
    }
}

#[test]
fn large_library_browse_pagination_scales_sublinearly() {
    let source = MockSource::new(10_000);
    let dispatcher = Dispatcher::new(&source, "http://127.0.0.1:8200");

    // First page (offset 0, count 50)
    let req1 = browse_request("0", "BrowseDirectChildren", 0, 50);
    let start1 = Instant::now();
    let resp1 = dispatcher.dispatch(&req1, None);
    let dur1 = start1.elapsed();

    // Later page (offset 5000, count 50)
    let req2 = browse_request("0", "BrowseDirectChildren", 5000, 50);
    let start2 = Instant::now();
    let resp2 = dispatcher.dispatch(&req2, None);
    let dur2 = start2.elapsed();

    assert_eq!(
        element_text(&resp1.body, "NumberReturned").as_deref(),
        Some("50")
    );
    assert_eq!(
        element_text(&resp1.body, "TotalMatches").as_deref(),
        Some("10000")
    );
    assert_eq!(
        element_text(&resp2.body, "NumberReturned").as_deref(),
        Some("50")
    );
    assert_eq!(
        element_text(&resp2.body, "TotalMatches").as_deref(),
        Some("10000")
    );

    // Ensure latency for 50 items remains under 50ms even over 10,000 items
    assert!(dur1.as_millis() < 50, "First page too slow: {:?}", dur1);
    assert!(dur2.as_millis() < 50, "Later page too slow: {:?}", dur2);
}
