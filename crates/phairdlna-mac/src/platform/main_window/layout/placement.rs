//! Position the three dashboard zones and their controls.
//!
//! What: maps measured zone heights to AppKit frames.
//! Why: keep the dashboard readable at wide and narrow window widths.
//! Example: the two information cards share one row when the viewport is wide.

use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::grid::{GridLayout, BUTTON_HEIGHT, GAP, PAD, PICKER_HEIGHT, TIGHT_GAP};
use super::reflow::{place, Heights};
use super::OverviewViews;

/// Places the full-width hero card and its three direct actions.
pub(super) fn place_hero(views: &OverviewViews, h: &Heights, grid: &GridLayout, top: f64) -> f64 {
    let height = 106.0
        + if h.notice > 0.0 {
            h.notice + TIGHT_GAP
        } else {
            0.0
        };
    views
        .status_card
        .setFrame(frame(grid.col1_x, top - height, grid.col_width, height));
    let left = grid.col1_x + PAD;
    let button_width = 112.0;
    let button_gap = 8.0;
    let action_width = button_width * 3.0 + button_gap * 2.0;
    let action_x = grid.col1_x + grid.col_width - PAD - action_width;
    views.controls.toggle.setFrame(frame(
        action_x,
        top - PAD - BUTTON_HEIGHT,
        button_width,
        BUTTON_HEIGHT,
    ));
    views.rescan_button.setFrame(frame(
        action_x + button_width + button_gap,
        top - PAD - BUTTON_HEIGHT,
        button_width,
        BUTTON_HEIGHT,
    ));
    views.settings_button.setFrame(frame(
        action_x + 2.0 * (button_width + button_gap),
        top - PAD - BUTTON_HEIGHT,
        button_width,
        BUTTON_HEIGHT,
    ));
    let text_width = (action_x - left - 12.0).max(200.0);
    let mut cursor = top - PAD;
    place(&views.heading, left, text_width, 28.0, &mut cursor, 2.0);
    place(&views.status, left, text_width, 22.0, &mut cursor, 2.0);
    place(&views.library, left, text_width, 20.0, &mut cursor, 0.0);
    if h.notice > 0.0 {
        views
            .notice
            .setFrame(frame(left, top - height + PAD, grid.inner_width, h.notice));
    }
    top - height - GAP
}

/// Places the folder card with its selector and paired actions.
pub(super) fn place_folders(
    views: &OverviewViews,
    h: &Heights,
    grid: &GridLayout,
    top: f64,
) -> f64 {
    let height = 96.0 + h.folders;
    views
        .folders_card
        .setFrame(frame(grid.col1_x, top - height, grid.col_width, height));
    let x = grid.col1_x + PAD;
    let right = x + grid.inner_width;
    let mut cursor = top - PAD;
    let title_width = grid.inner_width - 140.0;
    place(
        &views.folders_heading,
        x,
        title_width,
        22.0,
        &mut cursor,
        TIGHT_GAP,
    );
    views.add_folders.setFrame(frame(
        right - 140.0,
        top - PAD - BUTTON_HEIGHT,
        140.0,
        BUTTON_HEIGHT,
    ));
    place(
        &views.folders,
        x,
        grid.inner_width,
        h.folders,
        &mut cursor,
        TIGHT_GAP,
    );
    let picker_width = (grid.inner_width * 0.48).max(150.0);
    views.controls.folder_picker.setFrame(frame(
        x,
        cursor - PICKER_HEIGHT,
        picker_width,
        PICKER_HEIGHT,
    ));
    let action_gap = 8.0;
    let action_width = ((grid.inner_width - picker_width - action_gap) / 2.0).max(100.0);
    let action_x = x + picker_width + action_gap;
    views.controls.reveal_folder.setFrame(frame(
        action_x,
        cursor - BUTTON_HEIGHT,
        action_width,
        BUTTON_HEIGHT,
    ));
    views.controls.remove_folder.setFrame(frame(
        action_x + action_width + action_gap,
        cursor - BUTTON_HEIGHT,
        action_width,
        BUTTON_HEIGHT,
    ));
    top - height - GAP
}

/// Places network and activity cards at equal widths on the final row.
pub(super) fn place_info(
    views: &OverviewViews,
    h: &Heights,
    grid: &GridLayout,
    top: f64,
    height: f64,
) {
    let left_x = grid.col1_x;
    let right_x = if grid.is_two_col {
        grid.col2_x
    } else {
        grid.col1_x
    };
    let width = grid.col_width;
    let activity_top = if grid.is_two_col {
        top
    } else {
        top - height - GAP
    };
    views
        .info_card
        .setFrame(frame(left_x, top - height, width, height));
    views
        .activity_card
        .setFrame(frame(right_x, activity_top - height, width, height));
    place_info_content(
        &views.connection_heading,
        &views.connection,
        &views.read_only,
        left_x,
        grid,
        top,
        h,
    );
    place_activity_content(views, right_x, grid, activity_top, h);
}

fn place_info_content(
    heading: &objc2::rc::Retained<objc2_app_kit::NSTextField>,
    body: &objc2::rc::Retained<objc2_app_kit::NSTextField>,
    note: &objc2::rc::Retained<objc2_app_kit::NSTextField>,
    x: f64,
    grid: &GridLayout,
    top: f64,
    h: &Heights,
) {
    let mut cursor = top - PAD;
    place(
        heading,
        x + PAD,
        grid.inner_width,
        22.0,
        &mut cursor,
        TIGHT_GAP,
    );
    place(
        body,
        x + PAD,
        grid.inner_width,
        h.connection,
        &mut cursor,
        TIGHT_GAP,
    );
    place(
        note,
        x + PAD,
        grid.inner_width,
        h.read_only,
        &mut cursor,
        0.0,
    );
}

fn place_activity_content(views: &OverviewViews, x: f64, grid: &GridLayout, top: f64, h: &Heights) {
    let mut cursor = top - PAD;
    place(
        &views.activity_heading,
        x + PAD,
        grid.inner_width,
        22.0,
        &mut cursor,
        TIGHT_GAP,
    );
    place(
        &views.activity,
        x + PAD,
        grid.inner_width,
        h.activity,
        &mut cursor,
        0.0,
    );
}

fn frame(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}
