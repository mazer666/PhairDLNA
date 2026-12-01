//! Construction of the fixed-header, scrolling expert settings form.
//!
//! What: builds the seven grouped settings cards and a persistent save footer.
//! Why: long forms need one predictable scroll area and clear section boundaries.
//! Example: the first visible settings after opening are the top Server section.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSAutoresizingMaskOptions, NSButton, NSFont, NSScrollView, NSTabViewItem,
    NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::{ExpertForm, Input};
use crate::actions::MenuAction;
use crate::app::{ExpertConfigDraft, ExpertField};
use crate::platform::bridge::MenuTarget;
use crate::text::Strings;

mod choices;
mod fields;

const DOCUMENT_WIDTH: f64 = 740.0;
const SCROLL_Y: f64 = 56.0;
const SCROLL_HEIGHT: f64 = 446.0;

/// Builds the editable expert settings tab.
pub(crate) fn build_expert_tab(
    mtm: MainThreadMarker,
    draft: ExpertConfigDraft,
    strings: &Strings,
    target: &MenuTarget,
) -> (Retained<NSTabViewItem>, ExpertForm) {
    let tab = NSTabViewItem::new();
    tab.setLabel(&NSString::from_str(strings.text("prefs.tab_expert")));
    let root = NSView::new(mtm);
    root.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(808.0, 554.0),
    ));
    root.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    let fields = draft.fields();
    add_intro(&root, mtm, strings);
    let inputs = add_scrolling_fields(&root, mtm, &fields, strings, target);
    let (save, status) = add_save_controls(&root, mtm, strings, target);
    tab.setView(Some(&root));
    let form = ExpertForm {
        inputs,
        save,
        status,
        draft,
    };
    form.update_state(strings);
    (tab, form)
}

fn add_intro(root: &NSView, mtm: MainThreadMarker, strings: &Strings) {
    let intro = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.expert_intro")),
        mtm,
    );
    intro.setFrame(NSRect::new(
        NSPoint::new(16.0, 512.0),
        NSSize::new(776.0, 30.0),
    ));
    intro.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    intro.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewMinYMargin,
    );
    intro.setLineBreakMode(objc2_app_kit::NSLineBreakMode::ByWordWrapping);
    root.addSubview(&intro);
}

fn add_scrolling_fields(
    root: &NSView,
    mtm: MainThreadMarker,
    values: &[ExpertField],
    strings: &Strings,
    target: &MenuTarget,
) -> Vec<Input> {
    let scroll = NSScrollView::new(mtm);
    scroll.setFrame(NSRect::new(
        NSPoint::new(16.0, SCROLL_Y),
        NSSize::new(776.0, SCROLL_HEIGHT),
    ));
    scroll.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    scroll.setHasVerticalScroller(true);
    scroll.setHasHorizontalScroller(false);
    let height = document_height(values, strings);
    let document = NSView::new(mtm);
    document.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(DOCUMENT_WIDTH, height),
    ));
    let inputs = place_sections(&document, mtm, values, strings, target, height);
    scroll.setDocumentView(Some(&document));
    scroll
        .contentView()
        .scrollToPoint(NSPoint::new(0.0, (height - SCROLL_HEIGHT).max(0.0)));
    scroll.reflectScrolledClipView(&scroll.contentView());
    root.addSubview(&scroll);
    inputs
}

fn add_save_controls(
    root: &NSView,
    mtm: MainThreadMarker,
    strings: &Strings,
    target: &MenuTarget,
) -> (Retained<NSButton>, Retained<NSTextField>) {
    let save = NSButton::new(mtm);
    save.setTitle(&NSString::from_str(strings.text("prefs.expert_save")));
    save.setFrame(NSRect::new(
        NSPoint::new(612.0, 12.0),
        NSSize::new(180.0, 30.0),
    ));
    save.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewMinXMargin | NSAutoresizingMaskOptions::ViewMaxYMargin,
    );
    target.button_action(&save, MenuAction::SaveExpertSettings);
    root.addSubview(&save);
    let status = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.expert_save_help")),
        mtm,
    );
    status.setFrame(NSRect::new(
        NSPoint::new(16.0, 6.0),
        NSSize::new(580.0, 40.0),
    ));
    status.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    status.setLineBreakMode(objc2_app_kit::NSLineBreakMode::ByWordWrapping);
    status.setAccessibilityLabel(Some(&NSString::from_str(
        strings.text("prefs.expert_save_help"),
    )));
    status.setAutoresizingMask(NSAutoresizingMaskOptions::ViewMaxYMargin);
    root.addSubview(&status);
    (save, status)
}

fn document_height(values: &[ExpertField], strings: &Strings) -> f64 {
    let mut height = 16.0;
    for (start, end) in section_ranges(values) {
        height += fields::section_height(&values[start..end], strings) + 16.0;
    }
    height
}

fn place_sections(
    document: &NSView,
    mtm: MainThreadMarker,
    values: &[ExpertField],
    strings: &Strings,
    target: &MenuTarget,
    document_height: f64,
) -> Vec<Input> {
    let ranges = section_ranges(values);
    let mut top = document_height - 8.0;
    let mut inputs = Vec::with_capacity(values.len());
    for (start, end) in ranges {
        let group = fields::group_for(values[start].key).unwrap_or("server");
        let height = fields::section_height(&values[start..end], strings);
        let bottom = top - height;
        let key = format!("prefs.expert.section.{group}");
        let card =
            fields::add_section_card(document, mtm, target, strings.text(&key), bottom, height);
        let mut row_top = height - 48.0;
        for field in &values[start..end] {
            inputs.push(fields::build_input(&card, mtm, field, row_top, strings));
            row_top -= fields::row_height(field, strings);
            if field.key != values[end - 1].key {
                fields::add_divider(&card, mtm, row_top + 6.0);
            }
        }
        top = bottom - 16.0;
    }
    inputs
}

fn section_ranges(values: &[ExpertField]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for index in 1..=values.len() {
        if index == values.len()
            || fields::group_for(values[index].key) != fields::group_for(values[start].key)
        {
            ranges.push((start, index));
            start = index;
        }
    }
    ranges
}
