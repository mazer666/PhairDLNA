//! Two-column rows and section cards for expert settings.
//!
//! What: positions translated descriptions and compact native controls.
//! Why: descriptions need real wrapping space while inputs stay easy to scan.
//! Example: a boolean row shows its explanation on the left and switch on the right.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSBox, NSBoxType, NSButton, NSButtonType, NSControlStateValueOff,
    NSControlStateValueOn, NSFont, NSLineBreakMode, NSPopUpButton, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::super::{Editor, Input};
use super::choices;
use crate::app::{ExpertField, ExpertFieldKind};
use crate::platform::bridge::MenuTarget;
use crate::text::Strings;

const CARD_WIDTH: f64 = 620.0;
const LEFT_WIDTH: f64 = 350.0;

pub(super) fn group_for(key: &str) -> Option<&'static str> {
    match key {
        value if value.starts_with("server") => Some("server"),
        value if value.starts_with("transcode") => Some("transcode"),
        value if value.starts_with("network") => Some("network"),
        value if value.starts_with("library") => Some("library"),
        value if value.starts_with("limit") => Some("limits"),
        value if value.starts_with("security") => Some("security"),
        value if value.starts_with("logging") => Some("logging"),
        _ => None,
    }
}

pub(super) fn row_height(field: &ExpertField, strings: &Strings) -> f64 {
    let lines = help_lines(strings.text(field.help_key));
    18.0 + 4.0 + lines as f64 * 14.0 + 12.0
}

pub(super) fn section_height(fields: &[ExpertField], strings: &Strings) -> f64 {
    58.0 + fields
        .iter()
        .map(|field| row_height(field, strings))
        .sum::<f64>()
}

pub(super) fn add_section_card(
    document: &NSView,
    marker: MainThreadMarker,
    target: &MenuTarget,
    title: &str,
    y: f64,
    height: f64,
) -> Retained<NSBox> {
    let card = NSBox::new(marker);
    target.configure_card_box(&card);
    card.setFrame(NSRect::new(
        NSPoint::new(0.0, y),
        NSSize::new(CARD_WIDTH, height),
    ));
    let heading = NSTextField::wrappingLabelWithString(&NSString::from_str(title), marker);
    heading.setFrame(NSRect::new(
        NSPoint::new(16.0, height - 33.0),
        NSSize::new(CARD_WIDTH - 32.0, 20.0),
    ));
    heading.setFont(Some(&NSFont::boldSystemFontOfSize(13.0)));
    card.addSubview(&heading);
    document.addSubview(&card);
    card
}

pub(super) fn build_input(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    top: f64,
    strings: &Strings,
) -> Input {
    let label = strings.text(field.label_key);
    let help = strings.text(field.help_key);
    let row_height = row_height(field, strings);
    title_label(view, marker, label, top);
    let help_height = help_lines(help) as f64 * 14.0 + 2.0;
    let help_y = top - 18.0 - 4.0 - help_height;
    add_help_label(view, marker, help, help_y, help_height);
    let control_y = top - (row_height + control_height(field)) / 2.0;
    let (editor, choices) = build_editor(view, marker, field, label, help, control_y, strings);
    Input {
        key: field.key,
        editor,
        choice_values: choices,
    }
}

fn title_label(view: &NSView, marker: MainThreadMarker, label: &str, top: f64) {
    let title = NSTextField::wrappingLabelWithString(&NSString::from_str(label), marker);
    title.setFrame(NSRect::new(
        NSPoint::new(16.0, top - 18.0),
        NSSize::new(LEFT_WIDTH, 18.0),
    ));
    title.setFont(Some(&NSFont::boldSystemFontOfSize(12.5)));
    view.addSubview(&title);
}

fn add_help_label(view: &NSView, marker: MainThreadMarker, help: &str, y: f64, height: f64) {
    let explanation = NSTextField::wrappingLabelWithString(&NSString::from_str(help), marker);
    explanation.setFrame(NSRect::new(
        NSPoint::new(16.0, y),
        NSSize::new(LEFT_WIDTH, height),
    ));
    explanation.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    explanation.setTextColor(Some(&objc2_app_kit::NSColor::secondaryLabelColor()));
    explanation.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    explanation.setMaximumNumberOfLines(0);
    explanation.setToolTip(Some(&NSString::from_str(help)));
    explanation.setAccessibilityHelp(Some(&NSString::from_str(help)));
    view.addSubview(&explanation);
}

fn build_editor(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    y: f64,
    strings: &Strings,
) -> (Editor, Vec<String>) {
    match field.kind {
        ExpertFieldKind::Boolean => build_toggle(view, marker, field, label, help, y),
        ExpertFieldKind::Choice => build_choice(view, marker, field, label, help, y, strings),
        _ => build_text_editor(view, marker, field, label, help, y),
    }
}

fn build_toggle(
    view: &NSView,
    marker: MainThreadMarker,
    field: &ExpertField,
    label: &str,
    help: &str,
    y: f64,
) -> (Editor, Vec<String>) {
    let toggle = NSButton::new(marker);
    toggle.setButtonType(NSButtonType::Switch);
    toggle.setTitle(&NSString::from_str(""));
    toggle.setFrame(NSRect::new(
        NSPoint::new(460.0, y),
        NSSize::new(150.0, 24.0),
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
    y: f64,
    strings: &Strings,
) -> (Editor, Vec<String>) {
    let popup = NSPopUpButton::new(marker);
    popup.setFrame(NSRect::new(
        NSPoint::new(390.0, y),
        NSSize::new(220.0, 26.0),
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
    y: f64,
) -> (Editor, Vec<String>) {
    let width = if field.kind == ExpertFieldKind::Number {
        120.0
    } else {
        260.0
    };
    let x = 610.0 - width;
    let input = NSTextField::textFieldWithString(&NSString::from_str(&field.value), marker);
    input.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, 22.0)));
    input.setToolTip(Some(&NSString::from_str(help)));
    input.setAccessibilityLabel(Some(&NSString::from_str(label)));
    view.addSubview(&input);
    (Editor::Text(input), Vec::new())
}

fn control_height(field: &ExpertField) -> f64 {
    if field.kind == ExpertFieldKind::Choice {
        26.0
    } else {
        24.0
    }
}

fn help_lines(text: &str) -> usize {
    text.chars().count().div_ceil(48).max(1)
}

pub(super) fn add_divider(view: &NSView, marker: MainThreadMarker, y: f64) {
    let divider = NSBox::new(marker);
    divider.setBoxType(NSBoxType::Separator);
    divider.setFrame(NSRect::new(
        NSPoint::new(16.0, y),
        NSSize::new(CARD_WIDTH - 32.0, 1.0),
    ));
    view.addSubview(&divider);
}
