//! Read-only media-root list contents for the General card.
//!
//! What: formats configured root names and paths in a text view.
//! Why: the folders card can scroll without adding scrolling to the whole tab.
//! Example: each configured root appears as its name followed by its path.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAccessibility, NSAutoresizingMaskOptions, NSFont, NSTextView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use phairdlna_core::config::Config;

use crate::text::Strings;

pub(super) fn roots_view(
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
) -> Retained<NSTextView> {
    let view = NSTextView::new(marker);
    view.setEditable(false);
    view.setHorizontallyResizable(false);
    view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    view.setFont(Some(&NSFont::systemFontOfSize(12.0)));
    view.setAccessibilityLabel(Some(&NSString::from_str(
        strings.text("prefs.roots_header"),
    )));
    let text = roots_text(config, available, strings);
    let height = (text.lines().count().max(1) as f64 * 18.0).max(64.0);
    view.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(740.0, height),
    ));
    view.setString(&NSString::from_str(&text));
    view
}

fn roots_text(config: &Config, available: bool, strings: &Strings) -> String {
    if !available {
        return strings.text("prefs.value_unavailable").to_owned();
    }
    config
        .library
        .roots
        .iter()
        .map(|root| {
            strings.format(
                "prefs.general.root_entry",
                &[("name", &root.name), ("path", &root.path)],
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
