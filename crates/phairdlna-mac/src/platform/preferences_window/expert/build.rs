//! AppKit construction of the expert settings tab.
//!
//! What: lays out translated, editable settings and save feedback.
//! Why: view assembly stays separate from the typed configuration draft.
//! Example: `build_expert_tab` returns the tab and its retained controls.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSAutoresizingMaskOptions, NSButton, NSFont, NSScrollView, NSTabViewItem,
    NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::{ExpertForm, Input};
mod choices;
mod fields;
use crate::actions::MenuAction;
use crate::app::{ExpertConfigDraft, ExpertField};
use crate::platform::bridge::MenuTarget;
use crate::text::Strings;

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
    root.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    let fields = draft.fields();
    add_intro(&root, mtm, strings);
    let inputs = add_scrolling_fields(&root, mtm, &fields, strings);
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
        NSPoint::new(18.0, 440.0),
        NSSize::new(820.0, 38.0),
    ));
    intro.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    intro.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    root.addSubview(&intro);
}

fn add_scrolling_fields(
    root: &NSView,
    mtm: MainThreadMarker,
    fields: &[ExpertField],
    strings: &Strings,
) -> Vec<Input> {
    let scroll = NSScrollView::new(mtm);
    scroll.setFrame(NSRect::new(
        NSPoint::new(14.0, 62.0),
        NSSize::new(850.0, 370.0),
    ));
    scroll.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable
            | NSAutoresizingMaskOptions::ViewHeightSizable
            | NSAutoresizingMaskOptions::ViewMinYMargin,
    );
    scroll.setHasVerticalScroller(true);
    scroll.setHasHorizontalScroller(false);
    let document = NSView::new(mtm);
    let doc_height = document_height(fields, strings);
    document.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(825.0, doc_height),
    ));
    let inputs = place_fields(&document, mtm, fields, strings, doc_height);
    scroll.setDocumentView(Some(&document));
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
        NSPoint::new(680.0, 31.0),
        NSSize::new(160.0, 30.0),
    ));
    save.setAutoresizingMask(NSAutoresizingMaskOptions::ViewMinXMargin);
    target.button_action(&save, MenuAction::SaveExpertSettings);
    root.addSubview(&save);
    let status = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.expert_save_help")),
        mtm,
    );
    status.setFrame(NSRect::new(
        NSPoint::new(18.0, 2.0),
        NSSize::new(640.0, 42.0),
    ));
    status.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    status.setAccessibilityLabel(Some(&NSString::from_str(
        strings.text("prefs.expert_save_help"),
    )));
    root.addSubview(&status);
    (save, status)
}

fn document_height(fields: &[ExpertField], strings: &Strings) -> f64 {
    let rows = fields
        .iter()
        .map(|field| fields::row_height(field, strings))
        .sum::<f64>();
    rows + section_count(fields) as f64 * 30.0 + 20.0
}

fn section_count(fields: &[ExpertField]) -> usize {
    fields
        .iter()
        .enumerate()
        .filter(|(index, field)| {
            let group = fields::group_for(field.key);
            group.is_some() && (*index == 0 || fields::group_for(fields[index - 1].key) != group)
        })
        .count()
}

fn place_fields(
    document: &NSView,
    mtm: MainThreadMarker,
    fields: &[ExpertField],
    strings: &Strings,
    doc_height: f64,
) -> Vec<Input> {
    let mut prior_group = None;
    let mut top = doc_height - 10.0;
    let mut inputs = Vec::with_capacity(fields.len());
    for field in fields {
        let group = fields::group_for(field.key);
        if group.is_some() && group != prior_group {
            top -= 27.0;
            let key = format!("prefs.expert.section.{}", group.unwrap_or("server"));
            fields::add_section(document, mtm, strings.text(&key), top);
            top -= 3.0;
            prior_group = group;
        }
        inputs.push(fields::build_input(document, mtm, field, top, strings));
        top -= fields::row_height(field, strings);
    }
    inputs
}
