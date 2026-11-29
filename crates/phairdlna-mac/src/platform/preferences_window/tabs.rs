//! Tab construction for the native Preferences window.
//!
//! What: assembles the general, expert and About tabs with scalable content.
//! Why: the Preferences window keeps server values inspectable at larger text sizes.
//! Example: the validated config feeds both the General tab and the guided expert form.

use std::path::Path;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAutoresizingMaskOptions, NSScrollView, NSTabView, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use phairdlna_core::config::Config;

use super::controls::{PreferenceField, PreferenceTextView};
use super::expert::{build_expert_tab, ExpertForm};
use super::general::build_general_tab;
use crate::app::ExpertConfigDraft;
use crate::platform::bridge::MenuTarget;

pub(super) const TAB_WIDTH: f64 = 640.0;
pub(super) const TAB_HEIGHT: f64 = 475.0;

pub(super) struct PreferenceTabs {
    pub(super) tab_view: Retained<NSTabView>,
    pub(super) text_fields: Vec<PreferenceField>,
    pub(super) text_views: Vec<PreferenceTextView>,
    pub(super) expert_form: ExpertForm,
}

pub(super) fn build_tabs(
    mtm: MainThreadMarker,
    config_path: &Path,
    strings: &crate::text::Strings,
    target: &MenuTarget,
    can_save: bool,
) -> PreferenceTabs {
    let (config, config_available) = read_configuration(config_path);
    let tab_view = NSTabView::new(mtm);
    tab_view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    tab_view.setFrame(NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(TAB_WIDTH, TAB_HEIGHT),
    ));
    let general = build_general_tab(mtm, &config, config_available, strings);
    tab_view.addTabViewItem(&general.tab);
    let (expert_tab, expert_form) = build_expert_tab(
        mtm,
        ExpertConfigDraft::new(config.clone()),
        strings,
        target,
        can_save,
    );
    tab_view.addTabViewItem(&expert_tab);
    let (about_tab, about_fields) = super::super::about_tab::build_about_tab(mtm, strings);
    tab_view.addTabViewItem(&about_tab);
    let mut text_fields = general.text_fields;
    text_fields.extend(
        about_fields
            .into_iter()
            .map(|(field, frame)| PreferenceField {
                wrap_text: None,
                frame,
                field,
                font_size: 13.0,
            }),
    );
    PreferenceTabs {
        tab_view,
        text_fields,
        text_views: vec![PreferenceTextView {
            view: general.roots_view,
            font_size: 12.0,
            fixed_pitch: false,
        }],
        expert_form,
    }
}

fn read_configuration(config_path: &Path) -> (Config, bool) {
    let loaded_config = Config::load(config_path);
    let config_available = loaded_config.is_ok();
    let config = loaded_config.unwrap_or_default();
    (config, config_available)
}

pub(super) fn add_tab_scroll(
    mtm: MainThreadMarker,
    content: &NSView,
    tabs: &NSTabView,
) -> Retained<NSScrollView> {
    let scroll = NSScrollView::new(mtm);
    scroll.setFrame(NSRect::new(
        NSPoint::new(10.0, 90.0),
        NSSize::new(640.0, 490.0),
    ));
    scroll.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    scroll.setHasVerticalScroller(true);
    scroll.setHasHorizontalScroller(false);
    scroll.setDocumentView(Some(tabs));
    content.addSubview(&scroll);
    scroll
}

pub(super) fn tab_scroll_frame(content_size: NSSize) -> NSRect {
    let y = 90.0_f64;
    NSRect::new(
        NSPoint::new(10.0, y),
        NSSize::new(content_size.width - 20.0, content_size.height - y - 10.0),
    )
}
