//! Measure dashboard text and reflow the three zones.
//!
//! What: computes wrapped text heights and places the card stack.
//! Why: long localized text and folder names must remain visible.
//! Example: a narrow window gives each information card a full-width row.

use objc2_app_kit::{NSFont, NSLineBreakMode, NSTextField};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::geometry::centered_document_height;
use super::grid::{
    GridLayout, BODY_SIZE, BOTTOM_SPACE, GAP, GUIDANCE_SIZE, HEADING_SIZE, LINE_HEIGHT, MARGIN,
    PAD, SECTION_SIZE, STATUS_SIZE,
};
use super::placement::{place_folders, place_hero, place_info};
use super::OverviewViews;

/// Wrapped heights needed by the text inside each zone.
pub(super) struct Heights {
    pub folders: f64,
    pub connection: f64,
    pub activity: f64,
    pub notice: f64,
    pub read_only: f64,
}

impl OverviewViews {
    /// Reflows all dashboard content after text or viewport changes.
    pub(in crate::platform::main_window) fn reflow(&self) {
        configure_fonts(self);
        let width = self
            .document
            .enclosingScrollView()
            .map(|view| view.contentView().bounds().size.width)
            .unwrap_or(600.0);
        let grid = GridLayout::for_width(width);
        let heights = measure(self, &grid);
        let folder_height = 98.0 + heights.folders;
        let info_height = info_card_height(&heights);
        let hero_height = 116.0
            + if heights.notice > 0.0 {
                heights.notice + 6.0
            } else {
                0.0
            };
        let rows = if grid.is_two_col {
            hero_height + GAP + folder_height + GAP + info_height
        } else {
            hero_height + GAP + folder_height + GAP + 2.0 * info_height + GAP
        };
        let viewport_height = self
            .document
            .enclosingScrollView()
            .map(|view| view.contentView().bounds().size.height)
            .unwrap_or(620.0);
        let document_height = centered_document_height(36.0 + rows + BOTTOM_SPACE, viewport_height);
        let document_width = if grid.is_two_col {
            grid.col2_x + grid.col_width + MARGIN
        } else {
            grid.col_width + 2.0 * MARGIN
        };
        self.document
            .setFrameSize(NSSize::new(document_width, document_height));
        self.document.setBounds(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(document_width, document_height),
        ));
        let top = document_height - 18.0;
        let top = place_hero(self, &heights, &grid, top);
        let top = place_folders(self, &heights, &grid, top);
        place_info(self, &heights, &grid, top, info_height);
    }
}

fn configure_fonts(views: &OverviewViews) {
    views
        .heading
        .setFont(Some(&NSFont::boldSystemFontOfSize(HEADING_SIZE)));
    views
        .status
        .setFont(Some(&NSFont::boldSystemFontOfSize(STATUS_SIZE)));
    views
        .library
        .setFont(Some(&NSFont::systemFontOfSize(BODY_SIZE)));
    for heading in [
        &views.folders_heading,
        &views.connection_heading,
        &views.activity_heading,
    ] {
        heading.setFont(Some(&NSFont::boldSystemFontOfSize(SECTION_SIZE)));
    }
    for field in [
        &views.folders,
        &views.connection,
        &views.activity,
        &views.notice,
        &views.read_only,
    ] {
        field.setFont(Some(&NSFont::systemFontOfSize(BODY_SIZE)));
        field.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
        field.setMaximumNumberOfLines(0);
    }
}

fn measure(views: &OverviewViews, grid: &GridLayout) -> Heights {
    let notice = views.notice.stringValue().to_string();
    let full_w = grid.full_inner_width;
    let col_w = grid.inner_width;
    Heights {
        folders: height(&views.folders, full_w, BODY_SIZE),
        connection: height(&views.connection, col_w, BODY_SIZE),
        activity: height(&views.activity, col_w, BODY_SIZE),
        notice: if notice.is_empty() {
            0.0
        } else {
            wrapped_lines(&notice, GUIDANCE_SIZE, full_w) as f64 * 17.0
        },
        read_only: wrapped_lines(
            &views.read_only.stringValue().to_string(),
            GUIDANCE_SIZE,
            col_w,
        ) as f64
            * 17.0,
    }
}

fn height(field: &NSTextField, width: f64, font: f64) -> f64 {
    wrapped_lines(&field.stringValue().to_string(), font, width) as f64 * LINE_HEIGHT
}

fn info_card_height(h: &Heights) -> f64 {
    (22.0 + 6.0 + h.connection + 6.0 + h.read_only).max(22.0 + 6.0 + h.activity) + 2.0 * PAD
}

/// Conservative wrapping estimate for ordinary and wide-script characters.
fn wrapped_lines(text: &str, font_size: f64, width: f64) -> usize {
    let capacity = (width / font_size).floor().max(1.0) as usize;
    text.lines()
        .map(|line| line.chars().count().max(1).div_ceil(capacity))
        .sum::<usize>()
        .max(1)
}

/// Places a text field from a top edge and advances the next position.
pub(super) fn place(field: &NSTextField, x: f64, width: f64, height: f64, top: &mut f64, gap: f64) {
    *top -= height;
    field.setFrame(NSRect::new(
        NSPoint::new(x, *top),
        NSSize::new(width, height),
    ));
    *top -= gap;
}
