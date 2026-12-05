//! Position the three dashboard zones and their controls.
//!
//! What: maps measured zone heights to AppKit frames.
//! Why: keep the dashboard readable at wide and narrow window widths.
//! Example: the two information cards share one row when the viewport is wide.

use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::grid::{GridLayout, BUTTON_HEIGHT, GAP, PAD, PICKER_HEIGHT, TIGHT_GAP};
use super::reflow::{place, Heights};
use super::OverviewViews;

/// Places the full-width hero card and its direct actions.
pub(super) fn place_hero(views: &OverviewViews, h: &Heights, grid: &GridLayout, top: f64) -> f64 {
    let height = 116.0
        + if h.notice > 0.0 {
            h.notice + TIGHT_GAP
        } else {
            0.0
        };
    views
        .status_card
        .setFrame(frame(grid.col1_x, top - height, grid.full_width, height));
    let left = grid.col1_x + PAD;
    let button_gap = 8.0;
    let toggle_w = 136.0;
    let rescan_w = 126.0;
    let settings_w = 138.0;
    let action_width = toggle_w + rescan_w + settings_w + button_gap * 2.0;
    let action_x = grid.col1_x + grid.full_width - PAD - action_width;
    let btn_y = top - PAD - BUTTON_HEIGHT;
    views
        .controls
        .toggle
        .setFrame(frame(action_x, btn_y, toggle_w, BUTTON_HEIGHT));
    views.restart_button.setFrame(frame(
        action_x,
        btn_y - BUTTON_HEIGHT - 8.0,
        toggle_w,
        BUTTON_HEIGHT,
    ));
    views.rescan_button.setFrame(frame(
        action_x + toggle_w + button_gap,
        btn_y,
        rescan_w,
        BUTTON_HEIGHT,
    ));
    views.settings_button.setFrame(frame(
        action_x + toggle_w + rescan_w + button_gap * 2.0,
        btn_y,
        settings_w,
        BUTTON_HEIGHT,
    ));
    let text_width = (action_x - left - 16.0).max(200.0);
    let mut cursor = top - PAD;
    place(&views.heading, left, text_width, 28.0, &mut cursor, 4.0);
    place(&views.status, left, text_width, 22.0, &mut cursor, 4.0);
    place(&views.library, left, text_width, 20.0, &mut cursor, 0.0);
    if h.notice > 0.0 {
        views.notice.setFrame(frame(
            left,
            top - height + PAD,
            grid.full_inner_width,
            h.notice,
        ));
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
    let height = 98.0 + h.folders;
    views
        .folders_card
        .setFrame(frame(grid.col1_x, top - height, grid.full_width, height));
    let x = grid.col1_x + PAD;
    let right = x + grid.full_inner_width;
    let mut cursor = top - PAD;
    let add_w = 175.0;
    let title_width = (grid.full_inner_width - add_w - 12.0).max(160.0);
    place(
        &views.folders_heading,
        x,
        title_width,
        24.0,
        &mut cursor,
        TIGHT_GAP,
    );
    views.add_folders.setFrame(frame(
        right - add_w,
        top - PAD - BUTTON_HEIGHT + 4.0,
        add_w,
        BUTTON_HEIGHT,
    ));
    place(
        &views.folders,
        x,
        grid.full_inner_width,
        h.folders,
        &mut cursor,
        TIGHT_GAP,
    );
    let action_gap = 8.0;
    let reveal_w = 165.0;
    let remove_w = 165.0;
    let picker_width = (grid.full_inner_width - reveal_w - remove_w - action_gap * 2.0).max(180.0);
    views.controls.folder_picker.setFrame(frame(
        x,
        cursor - PICKER_HEIGHT,
        picker_width,
        PICKER_HEIGHT,
    ));
    let action_x = x + picker_width + action_gap;
    views.controls.reveal_folder.setFrame(frame(
        action_x,
        cursor - BUTTON_HEIGHT + 2.0,
        reveal_w,
        BUTTON_HEIGHT,
    ));
    views.controls.remove_folder.setFrame(frame(
        action_x + reveal_w + action_gap,
        cursor - BUTTON_HEIGHT + 2.0,
        remove_w,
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
