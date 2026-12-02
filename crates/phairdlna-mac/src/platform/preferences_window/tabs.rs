//! Tab construction for the native Preferences window.
//!
//! What: assembles the general, expert and About tabs with scalable content.
//! Why: the Preferences window keeps server values inspectable at larger text sizes.
//! Example: the validated config feeds both the General tab and the guided expert form.

use std::path::Path;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAutoresizingMaskOptions, NSTabView};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use phairdlna_core::config::Config;

use super::expert::{build_expert_tab, ExpertForm};
use super::general::build_general_tab;
use crate::app::ExpertConfigDraft;
use crate::platform::bridge::MenuTarget;

pub(super) const TAB_WIDTH: f64 = 828.0;
pub(super) const TAB_HEIGHT: f64 = 608.0;

pub(crate) struct PreferenceTabs {
    pub(crate) tab_view: Retained<NSTabView>,
    pub(crate) expert_form: ExpertForm,
}

pub(crate) fn build_tabs(
    mtm: MainThreadMarker,
    config_path: &Path,
    strings: &crate::text::Strings,
    target: &MenuTarget,
) -> PreferenceTabs {
    let (config, config_available) = read_configuration(config_path);
    let tab_view = NSTabView::new(mtm);
    tab_view.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    tab_view.setFrame(NSRect::new(
        NSPoint::new(16.0, 16.0),
        NSSize::new(TAB_WIDTH, TAB_HEIGHT),
    ));
    let general = build_general_tab(mtm, &config, config_available, strings, target);
    tab_view.addTabViewItem(&general.tab);
    let (expert_tab, expert_form) =
        build_expert_tab(mtm, ExpertConfigDraft::new(config.clone()), strings, target);
    tab_view.addTabViewItem(&expert_tab);
    let about_tab = super::super::about_tab::build_about_tab(mtm, strings, target);
    tab_view.addTabViewItem(&about_tab);
    PreferenceTabs {
        tab_view,
        expert_form,
    }
}

fn read_configuration(config_path: &Path) -> (Config, bool) {
    let loaded_config = Config::load(config_path);
    let config_available = loaded_config.is_ok();
    let config = loaded_config.unwrap_or_default();
    (config, config_available)
}
