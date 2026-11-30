//! Layout and controls for one expert setting row.
//!
//! What: places grouped labels, help and typed editors in the scroll document.
//! Why: each row needs enough height for translated text and its control.
//! Example: a choice field uses a native dropdown and preserves its typed value.

use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSButton, NSButtonType, NSControlStateValueOff, NSControlStateValueOn, NSFont,
    NSPopUpButton, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::super::{Editor, Input};
use super::choices;
use crate::app::{ExpertField, ExpertFieldKind};
use crate::text::Strings;

pub(super) fn build_input(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    top: f64,
    strings: &Strings,
) -> Input {
    let label = strings.text(field.label_key);
    let help = strings.text(field.help_key);
    let input_y = field_input_y(field, help, top);
    add_field_labels(view, marker, field, label, help, top);
    let (editor, choice_values) = build_editor(view, marker, field, label, help, input_y, strings);
    Input {
        key: field.key,
        editor,
        choice_values,
    }
}

fn add_field_labels(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    top: f64,
) {
    if field.kind != ExpertFieldKind::Boolean {
        let title = NSTextField::labelWithString(&NSString::from_str(label), marker);
        title.setFrame(NSRect::new(
            NSPoint::new(8.0, top - 20.0),
            NSSize::new(790.0, 20.0),
        ));
        title.setFont(Some(&NSFont::boldSystemFontOfSize(12.0)));
        view.addSubview(&title);
    }
    add_help_text(view, marker, field, help, top);
}

fn add_help_text(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    help: &str,
    top: f64,
) {
    let label_height = if field.kind == ExpertFieldKind::Boolean {
        0.0
    } else {
        20.0
    };
    let help_height = help_lines(help) as f64 * 14.0 + 2.0;
    let help_y = top - label_height - 4.0 - help_height;
    let explanation = NSTextField::wrappingLabelWithString(&NSString::from_str(help), marker);
    explanation.setFrame(NSRect::new(
        NSPoint::new(8.0, help_y),
        NSSize::new(790.0, help_height),
    ));
    explanation.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    explanation.setToolTip(Some(&NSString::from_str(help)));
    view.addSubview(&explanation);
}

fn field_input_y(field: &ExpertField, help: &str, top: f64) -> f64 {
    let label_height = if field.kind == ExpertFieldKind::Boolean {
        0.0
    } else {
        20.0
    };
    let help_height = help_lines(help) as f64 * 14.0 + 2.0;
    top - label_height - 4.0 - help_height - 4.0 - 22.0
}

fn build_editor(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    input_y: f64,
    strings: &Strings,
) -> (Editor, Vec<String>) {
    if field.kind == ExpertFieldKind::Boolean {
        return build_toggle(view, marker, field, label, help, input_y);
    }
    if field.kind == ExpertFieldKind::Choice {
        return build_choice(view, marker, field, label, help, input_y, strings);
    }
    build_text_editor(view, marker, field, label, help, input_y)
}

fn build_toggle(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    input_y: f64,
) -> (Editor, Vec<String>) {
    let toggle = NSButton::new(marker);
    toggle.setButtonType(NSButtonType::Switch);
    toggle.setTitle(&NSString::from_str(label));
    toggle.setFrame(NSRect::new(
        NSPoint::new(8.0, input_y),
        NSSize::new(790.0, 22.0),
    ));
    toggle.setState(if field.value == "true" {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
    toggle.setToolTip(Some(&NSString::from_str(help)));
    toggle.setAccessibilityLabel(Some(&NSString::from_str(label)));
    view.addSubview(&toggle);
    (Editor::Toggle(toggle), Vec::new())
}

fn build_choice(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    input_y: f64,
    strings: &Strings,
) -> (Editor, Vec<String>) {
    let popup = NSPopUpButton::new(marker);
    popup.setFrame(NSRect::new(
        NSPoint::new(8.0, input_y),
        NSSize::new(790.0, 26.0),
    ));
    let values = choices::add_choice_items(&popup, field, strings);
    popup.setToolTip(Some(&NSString::from_str(help)));
    popup.setAccessibilityLabel(Some(&NSString::from_str(label)));
    view.addSubview(&popup);
    (Editor::Choice(popup), values)
}

fn build_text_editor(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    input_y: f64,
) -> (Editor, Vec<String>) {
    let input = NSTextField::textFieldWithString(&NSString::from_str(&field.value), marker);
    input.setFrame(NSRect::new(
        NSPoint::new(8.0, input_y),
        NSSize::new(790.0, 22.0),
    ));
    input.setToolTip(Some(&NSString::from_str(help)));
    input.setAccessibilityLabel(Some(&NSString::from_str(label)));
    view.addSubview(&input);
    (Editor::Text(input), Vec::new())
}

pub(super) fn row_height(field: &ExpertField, strings: &Strings) -> f64 {
    let help = help_lines(strings.text(field.help_key));
    let label = if field.kind == ExpertFieldKind::Boolean {
        0.0
    } else {
        20.0
    };
    label + 4.0 + help as f64 * 14.0 + 2.0 + 4.0 + 22.0 + 12.0
}

fn help_lines(text: &str) -> usize {
    text.chars().count().div_ceil(110).max(1)
}

pub(super) fn group_for(key: &str) -> Option<&'static str> {
    match key {
        value if value.starts_with("server") => Some("server"),
        value if value.starts_with("network") => Some("network"),
        value if value.starts_with("library") => Some("library"),
        value if value.starts_with("limit") => Some("limits"),
        value if value.starts_with("security") => Some("security"),
        value if value.starts_with("logging") => Some("logging"),
        _ => None,
    }
}

pub(super) fn add_section(view: &NSView, marker: MainThreadMarker, title: &str, y: f64) {
    let heading = NSTextField::labelWithString(&NSString::from_str(title), marker);
    heading.setFrame(NSRect::new(NSPoint::new(8.0, y), NSSize::new(790.0, 22.0)));
    heading.setFont(Some(&NSFont::boldSystemFontOfSize(14.0)));
    view.addSubview(&heading);
}
