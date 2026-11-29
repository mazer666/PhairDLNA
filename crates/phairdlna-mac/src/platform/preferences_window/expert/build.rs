//! AppKit construction of the expert settings tab.
//!
//! What: lays out translated, editable settings and save feedback.
//! Why: view assembly stays separate from the typed configuration draft.
//! Example: `build_expert_tab` returns the tab and its retained controls.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSAutoresizingMaskOptions, NSButton, NSButtonType, NSControlStateValueOff,
    NSControlStateValueOn, NSFont, NSScrollView, NSTabViewItem, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::{Editor, ExpertForm, Input};
use crate::actions::MenuAction;
use crate::app::{ExpertConfigDraft, ExpertField, ExpertFieldKind};
use crate::platform::bridge::MenuTarget;
use crate::text::Strings;

/// Builds the editable expert settings tab.
pub(crate) fn build_expert_tab(
    mtm: MainThreadMarker,
    draft: ExpertConfigDraft,
    strings: &Strings,
    target: &MenuTarget,
    can_save: bool,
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
    let (confirmation, save, status) = add_save_controls(&root, mtm, strings, target);
    tab.setView(Some(&root));
    let form = ExpertForm {
        inputs,
        confirmation,
        save,
        status,
        draft,
    };
    form.update_state(can_save, strings);
    (tab, form)
}

fn add_intro(root: &NSView, mtm: MainThreadMarker, strings: &Strings) {
    let intro = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.expert_intro")),
        mtm,
    );
    intro.setFrame(NSRect::new(
        NSPoint::new(18.0, 440.0),
        NSSize::new(590.0, 38.0),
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
        NSSize::new(610.0, 370.0),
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
        NSSize::new(585.0, doc_height),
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
) -> (
    Retained<NSButton>,
    Retained<NSButton>,
    Retained<NSTextField>,
) {
    let confirmation = NSButton::new(mtm);
    confirmation.setButtonType(NSButtonType::Switch);
    confirmation.setTitle(&NSString::from_str(
        strings.text("prefs.expert_stopped_confirmation"),
    ));
    confirmation.setFrame(NSRect::new(
        NSPoint::new(18.0, 34.0),
        NSSize::new(430.0, 24.0),
    ));
    confirmation.setState(NSControlStateValueOff);
    confirmation.setAccessibilityLabel(Some(&NSString::from_str(
        strings.text("prefs.expert_stopped_confirmation"),
    )));
    root.addSubview(&confirmation);
    let save = NSButton::new(mtm);
    save.setTitle(&NSString::from_str(strings.text("prefs.expert_save")));
    save.setFrame(NSRect::new(
        NSPoint::new(452.0, 31.0),
        NSSize::new(160.0, 30.0),
    ));
    target.button_action(&save, MenuAction::SaveExpertSettings);
    root.addSubview(&save);
    let status = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.expert_save_help")),
        mtm,
    );
    status.setFrame(NSRect::new(
        NSPoint::new(18.0, 2.0),
        NSSize::new(620.0, 30.0),
    ));
    status.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    status.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    status.setAccessibilityLabel(Some(&NSString::from_str(
        strings.text("prefs.expert_save_help"),
    )));
    root.addSubview(&status);
    (confirmation, save, status)
}

fn document_height(fields: &[ExpertField], strings: &Strings) -> f64 {
    let rows = fields
        .iter()
        .map(|field| row_height(field, strings))
        .sum::<f64>();
    rows + section_count(fields) as f64 * 30.0 + 20.0
}

fn section_count(fields: &[ExpertField]) -> usize {
    fields
        .iter()
        .enumerate()
        .filter(|(index, field)| {
            let group = group_for(field.key);
            group.is_some() && (*index == 0 || group_for(fields[index - 1].key) != group)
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
        let group = group_for(field.key);
        if group.is_some() && group != prior_group {
            top -= 27.0;
            let key = format!("prefs.expert.section.{}", group.unwrap_or("server"));
            add_section(document, mtm, strings.text(&key), top);
            top -= 3.0;
            prior_group = group;
        }
        inputs.push(build_input(document, mtm, field, top, strings));
        top -= row_height(field, strings);
    }
    inputs
}

fn build_input(
    view: &NSView,
    mtm: MainThreadMarker,
    field: &ExpertField,
    top: f64,
    strings: &Strings,
) -> Input {
    let label = strings.text(field.label_key);
    let help = strings.text(field.help_key);
    let lines = help_lines(help);
    let help_height = lines as f64 * 14.0 + 2.0;
    let label_height = if field.kind == ExpertFieldKind::Boolean {
        0.0
    } else {
        20.0
    };
    let help_y = top - label_height - 4.0 - help_height;
    let input_y = help_y - 4.0 - 22.0;
    if field.kind != ExpertFieldKind::Boolean {
        let title = NSTextField::labelWithString(&NSString::from_str(label), mtm);
        title.setFrame(NSRect::new(
            NSPoint::new(8.0, top - 20.0),
            NSSize::new(555.0, 20.0),
        ));
        title.setFont(Some(&NSFont::boldSystemFontOfSize(12.0)));
        view.addSubview(&title);
    }
    let explanation = NSTextField::wrappingLabelWithString(&NSString::from_str(help), mtm);
    explanation.setFrame(NSRect::new(
        NSPoint::new(8.0, help_y),
        NSSize::new(555.0, help_height),
    ));
    explanation.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    explanation.setToolTip(Some(&NSString::from_str(help)));
    view.addSubview(&explanation);
    let editor = if field.kind == ExpertFieldKind::Boolean {
        let toggle = NSButton::new(mtm);
        toggle.setButtonType(NSButtonType::Switch);
        toggle.setTitle(&NSString::from_str(label));
        toggle.setFrame(NSRect::new(
            NSPoint::new(8.0, input_y),
            NSSize::new(555.0, 22.0),
        ));
        toggle.setState(if field.value == "true" {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
        toggle.setToolTip(Some(&NSString::from_str(help)));
        toggle.setAccessibilityLabel(Some(&NSString::from_str(label)));
        view.addSubview(&toggle);
        Editor::Toggle(toggle)
    } else {
        let input = NSTextField::textFieldWithString(&NSString::from_str(&field.value), mtm);
        input.setFrame(NSRect::new(
            NSPoint::new(8.0, input_y),
            NSSize::new(555.0, 22.0),
        ));
        input.setToolTip(Some(&NSString::from_str(help)));
        input.setAccessibilityLabel(Some(&NSString::from_str(label)));
        view.addSubview(&input);
        Editor::Text(input)
    };
    Input {
        key: field.key,
        editor,
    }
}

fn row_height(field: &ExpertField, strings: &Strings) -> f64 {
    let help = help_lines(strings.text(field.help_key));
    let label = if field.kind == ExpertFieldKind::Boolean {
        0.0
    } else {
        20.0
    };
    label + 4.0 + help as f64 * 14.0 + 2.0 + 4.0 + 22.0 + 12.0
}

fn help_lines(text: &str) -> usize {
    let character_count = text.chars().count();
    character_count.div_ceil(78).max(1)
}

fn group_for(key: &str) -> Option<&'static str> {
    [
        "server", "network", "library", "limit", "security", "logging",
    ]
    .into_iter()
    .find(|prefix| key.starts_with(prefix))
}

fn add_section(view: &NSView, mtm: MainThreadMarker, title: &str, y: f64) {
    let heading = NSTextField::labelWithString(&NSString::from_str(title), mtm);
    heading.setFrame(NSRect::new(NSPoint::new(8.0, y), NSSize::new(555.0, 22.0)));
    heading.setFont(Some(&NSFont::boldSystemFontOfSize(14.0)));
    view.addSubview(&heading);
}
