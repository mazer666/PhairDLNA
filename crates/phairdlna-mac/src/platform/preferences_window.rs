//! Native preferences window for macOS.
//!
//! What: displays general and expert server preferences in native tabs.
//! Why: advanced changes need typed controls, contextual help and validated writes.
//! Example: users inspect folders and edit advanced settings with guidance.

use std::path::Path;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAutoresizingMaskOptions, NSFont, NSPanel, NSTabView, NSWindowStyleMask};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

pub(crate) mod expert;
pub(crate) mod general;
pub(crate) mod tabs;
use crate::platform::bridge::MenuTarget;
use tabs::build_tabs;

/// Holds the open preferences window and its controls.
pub struct PreferencesWindow {
    /// The window panel itself.
    pub panel: Retained<NSPanel>,
    tab_view: Retained<NSTabView>,
    expert_form: expert::ExpertForm,
}

impl PreferencesWindow {
    /// Builds the preferences window panel.
    pub fn new(
        mtm: MainThreadMarker,
        config_path: &Path,
        strings: &crate::text::Strings,
        target: &MenuTarget,
    ) -> Self {
        let panel = create_panel(mtm, strings);
        let Some(content) = panel.contentView() else {
            return Self::fallback(mtm, panel, strings, target);
        };
        let tabs = build_tabs(mtm, config_path, strings, target);
        content.addSubview(&tabs.tab_view);
        let window = Self {
            panel,
            tab_view: tabs.tab_view,
            expert_form: tabs.expert_form,
        };
        window.apply_layout();
        window
    }

    fn fallback(
        mtm: MainThreadMarker,
        panel: Retained<NSPanel>,
        strings: &crate::text::Strings,
        target: &MenuTarget,
    ) -> Self {
        let (_, expert_form) = expert::build_expert_tab(
            mtm,
            crate::app::ExpertConfigDraft::new(phairdlna_core::config::Config::default()),
            strings,
            target,
        );
        Self {
            panel,
            tab_view: NSTabView::new(mtm),
            expert_form,
        }
    }

    /// Applies the standard system fonts and the height the content needs.
    ///
    /// The window uses the standard fonts of macOS; a long value keeps the
    /// height it needs, so that it is not clipped.
    fn apply_layout(&self) {
        self.tab_view.setFont(&NSFont::systemFontOfSize(13.0));
        let content_size = self
            .panel
            .contentView()
            .map(|view| view.bounds().size)
            .unwrap_or(NSSize::new(900.0, 590.0));
        self.tab_view.setFrame(NSRect::new(
            NSPoint::new(16.0, 16.0),
            NSSize::new(content_size.width - 32.0, content_size.height - 32.0),
        ));
        self.tab_view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
    }

    /// Displays the window and brings it to front.
    pub fn show(&self, mtm: MainThreadMarker) {
        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
        let _ = app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Regular);
        self.panel.makeKeyAndOrderFront(None);
        app.activate();
    }

    /// Reads the draft controls before an expert save.
    pub fn expert_values(
        &self,
    ) -> Result<crate::app::ExpertConfigDraft, crate::app::SettingsError> {
        self.expert_form.values()
    }

    /// Updates the save control from the direct port-availability check.
    pub fn refresh_expert_save_controls(&self, strings: &crate::text::Strings) {
        self.expert_form.update_state(strings);
    }

    /// Marks the currently displayed draft as the saved baseline.
    pub fn expert_saved(&mut self, config: phairdlna_core::config::Config) {
        self.expert_form.record_saved(config);
    }

    /// Shows save, validation or recovery feedback in the expert tab itself.
    pub fn set_expert_status(&self, text: &str) {
        self.expert_form.set_status(text);
    }
}

fn create_panel(mtm: MainThreadMarker, strings: &crate::text::Strings) -> Retained<NSPanel> {
    let panel = NSPanel::new(mtm);
    panel.setContentSize(NSSize::new(860.0, 640.0));
    panel.setMinSize(NSSize::new(740.0, 520.0));
    panel.setStyleMask(
        NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Resizable
            | NSWindowStyleMask::Miniaturizable,
    );
    let title_ns = NSString::from_str(strings.text("prefs.title"));
    panel.setTitle(&title_ns);
    panel
}
