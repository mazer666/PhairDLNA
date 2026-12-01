//! About tab for the native Preferences window.
//!
//! What: presents project identity, version, licence and repository in a card.
//! Why: project details stay readable at different window sizes.
//! Example: the repository address wraps within the centred About card.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBox, NSFont, NSLineBreakMode, NSTabViewItem, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::platform::bridge::MenuTarget;
use crate::text::Strings;
use phairdlna_core::PROJECT_VERSION;

/// The public GitHub repository URL of PhairDLNA.
pub const REPO_URL: &str = "https://github.com/mazer666/PhairDLNA";

/// Builds the About tab as a centred native card.
pub fn build_about_tab(
    mtm: MainThreadMarker,
    strings: &Strings,
    target: &MenuTarget,
) -> Retained<NSTabViewItem> {
    let tab = NSTabViewItem::new();
    tab.setLabel(&NSString::from_str(strings.text("prefs.tab_about")));
    let view = NSView::new(mtm);
    view.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(808.0, 554.0),
    ));
    view.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    let card = NSBox::new(mtm);
    target.configure_card_box(&card);
    card.setFrame(NSRect::new(
        NSPoint::new(114.0, 120.0),
        NSSize::new(600.0, 340.0),
    ));
    card.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewMinXMargin
            | NSAutoresizingMaskOptions::ViewMaxXMargin
            | NSAutoresizingMaskOptions::ViewMinYMargin
            | NSAutoresizingMaskOptions::ViewMaxYMargin,
    );
    for (field, frame) in fields(mtm, strings) {
        field.setFrame(frame);
        card.addSubview(&field);
    }
    view.addSubview(&card);
    tab.setView(Some(&view));
    tab
}

fn fields(mtm: MainThreadMarker, strings: &Strings) -> Vec<(Retained<NSTextField>, NSRect)> {
    let version = strings.format("prefs.about_version", &[("version", PROJECT_VERSION)]);
    let repository = strings.format("prefs.about_repo", &[("url", REPO_URL)]);
    vec![
        field(
            mtm,
            strings.text("prefs.about_title"),
            FieldLayout::new(28.0, 264.0, 544.0, 28.0, 18.0, true),
        ),
        field(
            mtm,
            strings.text("prefs.about_desc"),
            FieldLayout::new(28.0, 192.0, 544.0, 56.0, 13.0, false),
        ),
        field(
            mtm,
            &version,
            FieldLayout::new(28.0, 144.0, 544.0, 24.0, 12.0, false),
        ),
        field(
            mtm,
            strings.text("prefs.about_license"),
            FieldLayout::new(28.0, 108.0, 544.0, 24.0, 12.0, false),
        ),
        field(
            mtm,
            &repository,
            FieldLayout::new(28.0, 48.0, 544.0, 48.0, 12.0, false),
        ),
    ]
}

struct FieldLayout {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    size: f64,
    bold: bool,
}

impl FieldLayout {
    fn new(x: f64, y: f64, width: f64, height: f64, size: f64, bold: bool) -> Self {
        Self {
            x,
            y,
            width,
            height,
            size,
            bold,
        }
    }
}

fn field(
    mtm: MainThreadMarker,
    value: &str,
    layout: FieldLayout,
) -> (Retained<NSTextField>, NSRect) {
    let label = NSTextField::wrappingLabelWithString(&NSString::from_str(value), mtm);
    let font = if layout.bold {
        NSFont::boldSystemFontOfSize(layout.size)
    } else {
        NSFont::systemFontOfSize(layout.size)
    };
    label.setFont(Some(&font));
    label.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    label.setMaximumNumberOfLines(0);
    let frame = NSRect::new(
        NSPoint::new(layout.x, layout.y),
        NSSize::new(layout.width, layout.height),
    );
    (label, frame)
}
