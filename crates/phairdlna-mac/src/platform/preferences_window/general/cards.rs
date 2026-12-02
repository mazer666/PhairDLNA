//! Native cards for the General preferences tab.
//!
//! What: lays out server, folders and transcoding summaries.
//! Why: word-wrapped values and a bounded folder viewport avoid clipped content.
//! Example: many roots remain readable in the independently scrollable list.
use super::folders::roots_view;
use super::GeneralTab;
use crate::platform::bridge::MenuTarget;
use crate::text::Strings;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSAutoresizingMaskOptions, NSBox, NSFont, NSLineBreakMode, NSScrollView,
    NSTabViewItem, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use phairdlna_core::config::Config;
const WIDTH: f64 = 788.0;
pub(super) fn build(
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
    target: &MenuTarget,
) -> GeneralTab {
    let tab = NSTabViewItem::new();
    tab.setLabel(&NSString::from_str(strings.text("prefs.tab_general")));
    let root = NSView::new(marker);
    root.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(808.0, 554.0),
    ));
    root.setAutoresizingMask(
        objc2_app_kit::NSAutoresizingMaskOptions::ViewWidthSizable
            | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    let stack = general_stack(marker);
    server_card(&stack, marker, config, available, strings, target);
    folders_card(&stack, marker, config, available, strings, target);
    audio_card(&stack, marker, config, available, strings, target);
    root.addSubview(&stack);
    tab.setView(Some(&root));
    GeneralTab { tab }
}
fn general_stack(marker: MainThreadMarker) -> Retained<NSView> {
    let stack = NSView::new(marker);
    stack.setFrame(NSRect::new(
        NSPoint::new(0.0, 75.0),
        NSSize::new(828.0, 430.0),
    ));
    stack.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable
            | NSAutoresizingMaskOptions::ViewMinYMargin
            | NSAutoresizingMaskOptions::ViewMaxYMargin,
    );
    stack
}

fn server_card(
    root: &NSView,
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
    target: &MenuTarget,
) {
    let card = card(marker, target, 15.0, 295.0, WIDTH, 135.0);
    heading(
        &card,
        marker,
        strings.text("prefs.general.server_network"),
        99.0,
    );
    row(
        &card,
        marker,
        strings.text("prefs.server_name"),
        show(config.server.device_name.clone(), available, strings),
        69.0,
        26.0,
        true,
    );
    row(
        &card,
        marker,
        strings.text("prefs.http_port"),
        show(config.server.http_port.to_string(), available, strings),
        35.0,
        24.0,
        false,
    );
    root.addSubview(&card);
}

fn folders_card(
    root: &NSView,
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
    target: &MenuTarget,
) {
    let card = card(marker, target, 15.0, 153.0, WIDTH, 132.0);
    heading(&card, marker, strings.text("prefs.general.folders"), 98.0);
    add_folder_list(&card, marker, config, available, strings);
    root.addSubview(&card);
}

fn add_folder_list(
    card: &NSBox,
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
) {
    let hint = text(
        marker,
        strings.text("prefs.roots_read_only"),
        TextLayout::new(18.0, 78.0, 750.0, 14.0, 11.0, true),
    );
    hint.setTextColor(Some(&objc2_app_kit::NSColor::secondaryLabelColor()));
    card.addSubview(&hint);
    let scroll = NSScrollView::new(marker);
    scroll.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    scroll.setFrame(NSRect::new(
        NSPoint::new(18.0, 10.0),
        NSSize::new(750.0, 60.0),
    ));
    scroll.setHasVerticalScroller(true);
    scroll.setHasHorizontalScroller(false);
    scroll.setDocumentView(Some(&roots_view(marker, config, available, strings)));
    card.addSubview(&scroll);
}

fn audio_card(
    root: &NSView,
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
    target: &MenuTarget,
) {
    let card = card(marker, target, 15.0, 10.0, WIDTH, 133.0);
    heading(&card, marker, strings.text("prefs.general.audio"), 106.0);
    add_audio_rows(&card, marker, config, available, strings);
    let hint = text(
        marker,
        strings.text("prefs.general.audio_hint"),
        TextLayout::new(18.0, 2.0, 750.0, 14.0, 10.0, true),
    );
    hint.setTextColor(Some(&objc2_app_kit::NSColor::secondaryLabelColor()));
    card.addSubview(&hint);
    root.addSubview(&card);
}

fn add_audio_rows(
    card: &NSBox,
    marker: MainThreadMarker,
    config: &Config,
    available: bool,
    strings: &Strings,
) {
    let rows = audio_rows(config, available, strings);
    for (label_key, value, y, height, wraps) in rows {
        row(
            card,
            marker,
            strings.text(label_key),
            show(value, available, strings),
            y,
            height,
            wraps,
        );
    }
}

fn audio_rows(
    config: &Config,
    available: bool,
    strings: &Strings,
) -> [(&'static str, String, f64, f64, bool); 4] {
    let state = match (available, config.transcode.enabled) {
        (false, _) => strings.text("prefs.value_unavailable"),
        (true, true) => strings.text("prefs.general.enabled"),
        (true, false) => strings.text("prefs.general.disabled"),
    }
    .to_owned();
    let codec = config
        .transcode
        .target_audio_codec
        .as_deref()
        .unwrap_or("ac3")
        .to_owned();
    let command = match phairdlna_core::transcode::detect_ffmpeg(config.transcode.command.as_deref()) {
        phairdlna_core::transcode::FfmpegSource::Configured(path) => {
            path.to_string_lossy().into_owned()
        }
        phairdlna_core::transcode::FfmpegSource::Bundled(_) => {
            strings.text("prefs.general.ffmpeg_bundled").to_owned()
        }
        phairdlna_core::transcode::FfmpegSource::System(path) => {
            let path_text = path.to_string_lossy();
            strings.format("prefs.general.ffmpeg_system", &[("path", &path_text)])
        }
        phairdlna_core::transcode::FfmpegSource::Missing => {
            strings.text("prefs.general.not_configured").to_owned()
        }
    };
    let seconds = config.transcode.max_process_duration_seconds.to_string();
    let duration = strings.format("prefs.general.duration_value", &[("seconds", &seconds)]);
    [
        ("prefs.general.transcode_enabled", state, 84.0, 18.0, false),
        ("prefs.general.codec", codec, 65.0, 18.0, false),
        ("prefs.general.command", command, 39.0, 24.0, true),
        ("prefs.general.duration", duration, 19.0, 16.0, false),
    ]
}

fn card(
    marker: MainThreadMarker,
    target: &MenuTarget,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Retained<NSBox> {
    let view = NSBox::new(marker);
    target.configure_card_box(&view);
    view.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
    view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    view
}

fn heading(card: &NSBox, marker: MainThreadMarker, value: &str, y: f64) {
    let label = text(
        marker,
        value,
        TextLayout::new(18.0, y, 748.0, 22.0, 14.0, false),
    );
    label.setFont(Some(&NSFont::boldSystemFontOfSize(14.0)));
    card.addSubview(&label);
}

fn row(
    card: &NSBox,
    marker: MainThreadMarker,
    label: &str,
    value: String,
    y: f64,
    height: f64,
    wrap: bool,
) {
    let key = text(
        marker,
        label,
        TextLayout::new(18.0, y, 245.0, height, 12.0, false),
    );
    key.setFont(Some(&NSFont::boldSystemFontOfSize(12.0)));
    let value = text(
        marker,
        &value,
        TextLayout::new(270.0, y, 498.0, height, 12.0, wrap),
    );
    value.setAccessibilityLabel(Some(&NSString::from_str(label)));
    card.addSubview(&key);
    card.addSubview(&value);
}

struct TextLayout {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    size: f64,
    wrap: bool,
}

impl TextLayout {
    fn new(x: f64, y: f64, width: f64, height: f64, size: f64, wrap: bool) -> Self {
        Self {
            x,
            y,
            width,
            height,
            size,
            wrap,
        }
    }
}

fn text(marker: MainThreadMarker, value: &str, layout: TextLayout) -> Retained<NSTextField> {
    let field = NSTextField::wrappingLabelWithString(&NSString::from_str(value), marker);
    field.setFrame(NSRect::new(
        NSPoint::new(layout.x, layout.y),
        NSSize::new(layout.width, layout.height),
    ));
    field.setFont(Some(&NSFont::systemFontOfSize(layout.size)));
    field.setLineBreakMode(if layout.wrap {
        NSLineBreakMode::ByWordWrapping
    } else {
        NSLineBreakMode::ByTruncatingTail
    });
    field.setMaximumNumberOfLines(if layout.wrap { 2 } else { 1 });
    field.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    field
}

fn show(value: String, available: bool, strings: &Strings) -> String {
    if available {
        value
    } else {
        strings.text("prefs.value_unavailable").to_owned()
    }
}
