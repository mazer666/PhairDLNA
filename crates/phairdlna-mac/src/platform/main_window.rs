//! Native overview window for the PhairDLNA server.
//!
//! What: the primary native window for server status and shared media folders.
//! Why: ordinary users need a clear home for setup and status without a browser.
//! Example: launching the app opens this standard window; the menu bar remains a quick route back.

use std::path::Path;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSAutoresizingMaskOptions, NSFont, NSScrollView, NSTabView, NSTabViewItem,
    NSView, NSViewController, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::bridge::MenuTarget;
use super::preferences_window::expert::ExpertForm;
use crate::app::ServerSettings;
use crate::model::{ServerSnapshot, ServerState};
use crate::text::Strings;

mod layout;
use layout::OverviewViews;

/// The overview window and its responsive, scrollable tabs.
pub struct MainWindow {
    window: Retained<NSWindow>,
    views: OverviewViews,
    tab_view: Retained<NSTabView>,
    expert_form: ExpertForm,
    /// Keeps the AppKit target alive for as long as its button exists.
    _target: MenuTarget,
}

impl MainWindow {
    /// Creates the main window with integrated Overview, General, Expert, and About tabs.
    pub fn new(
        mtm: MainThreadMarker,
        config_path: &Path,
        strings: &Strings,
        snapshot: &ServerSnapshot,
        target: MenuTarget,
        notice: Option<&str>,
        folder_action_available: bool,
        settings: &ServerSettings,
    ) -> Self {
        let views = OverviewViews::new(mtm, strings, &target, settings);
        let scroll = NSScrollView::new(mtm);
        scroll.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(840.0, 600.0),
        ));
        scroll.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        scroll.setHasVerticalScroller(true);
        scroll.setHasHorizontalScroller(false);
        scroll.setDocumentView(Some(&views.document));

        let tabs = super::preferences_window::tabs::build_tabs(mtm, config_path, strings, &target);
        let overview_item = NSTabViewItem::new();
        overview_item.setLabel(&NSString::from_str(strings.text("overview.tab_overview")));
        overview_item.setView(Some(&scroll));
        tabs.tab_view.insertTabViewItem_atIndex(&overview_item, 0);
        tabs.tab_view.selectTabViewItemAtIndex(0);
        tabs.tab_view.setFont(&NSFont::systemFontOfSize(13.0));
        tabs.tab_view.setFrame(NSRect::new(
            NSPoint::new(12.0, 12.0),
            NSSize::new(876.0, 636.0),
        ));
        tabs.tab_view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );

        let container = NSView::new(mtm);
        container.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(900.0, 660.0),
        ));
        container.addSubview(&tabs.tab_view);

        let controller = NSViewController::new(mtm);
        controller.setView(&container);
        let window = NSWindow::windowWithContentViewController(&controller);
        window.setContentSize(NSSize::new(900.0, 660.0));
        window.setStyleMask(
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable
                | NSWindowStyleMask::Resizable,
        );
        window.setContentMinSize(NSSize::new(720.0, 540.0));
        window.setTitle(&NSString::from_str(strings.text("overview.title")));
        window.center();
        target.attach_window_delegate(&window);

        let result = Self {
            window,
            views,
            tab_view: tabs.tab_view,
            expert_form: tabs.expert_form,
            _target: target,
        };
        result.update(strings, snapshot, notice, folder_action_available, settings);
        result
    }

    /// Updates visible state, then reflows every section.
    pub fn update(
        &self,
        strings: &Strings,
        snapshot: &ServerSnapshot,
        notice: Option<&str>,
        folder_action_available: bool,
        settings: &ServerSettings,
    ) {
        let content = crate::overview::overview_content(strings, snapshot);
        self.views.status.setStringValue(&NSString::from_str(
            &strings.format("overview.status_badge", &[("state", &content.state)]),
        ));
        self.update_status_color(snapshot.state);
        self.views
            .library
            .setStringValue(&NSString::from_str(&content.library));
        self.views
            .folders
            .setStringValue(&NSString::from_str(&content.folders));
        self.views
            .connection
            .setStringValue(&NSString::from_str(&content.connection));
        self.views
            .activity
            .setStringValue(&NSString::from_str(&content.activity));
        self.views
            .read_only
            .setStringValue(&NSString::from_str(strings.text("overview.read_only")));
        self.views
            .notice
            .setStringValue(&NSString::from_str(notice.unwrap_or_default()));
        let folder_action = if folder_action_available {
            strings.text("overview.add_folders")
        } else {
            strings.text("overview.folder_setup_unavailable")
        };
        self.views
            .add_folders
            .setTitle(&NSString::from_str(folder_action));
        self.views.add_folders.setEnabled(folder_action_available);
        self.views.controls.set_toggle(
            strings,
            crate::overview::server_toggle(snapshot.state),
            &self._target,
        );
        self.views.restart_button.setEnabled(
            snapshot.state != ServerState::Checking && snapshot.state != ServerState::Starting,
        );
        self.set_scan_action(strings, snapshot.state);
        self.views.controls.set_roots(strings, &settings.roots);
        self.views.reflow();
    }

    /// The path of the shared folder the user chose in the list.
    pub fn selected_root(&self) -> Option<String> {
        self.views.controls.selected_root()
    }

    fn update_status_color(&self, state: ServerState) {
        let color = match state {
            ServerState::Checking
            | ServerState::Starting
            | ServerState::Stopped
            | ServerState::Unavailable => objc2_app_kit::NSColor::secondaryLabelColor(),
            ServerState::Running => objc2_app_kit::NSColor::systemGreenColor(),
            ServerState::Scanning | ServerState::Degraded => {
                objc2_app_kit::NSColor::systemOrangeColor()
            }
            ServerState::Refused => objc2_app_kit::NSColor::systemRedColor(),
        };
        self.views.status.setTextColor(Some(&color));
    }

    /// Shows the rescan or cancel control for the current server state.
    fn set_scan_action(&self, strings: &Strings, state: ServerState) {
        let scanning = state == ServerState::Scanning;
        let action = if scanning {
            crate::actions::MenuAction::CancelScan
        } else {
            crate::actions::MenuAction::RescanLibrary
        };
        let key = if scanning {
            "overview.cancel_scan"
        } else {
            "overview.rescan"
        };
        self.views
            .rescan_button
            .setTitle(&NSString::from_str(strings.text(key)));
        let image = crate::platform::icon::action_image_of(&action);
        self._target
            .configure_push_button(&self.views.rescan_button, image.as_deref());
        self._target
            .button_action(&self.views.rescan_button, action);
        self.views.rescan_button.setEnabled(matches!(
            state,
            ServerState::Running | ServerState::Scanning
        ));
    }

    /// Shows and activates the window.
    pub fn show(&self, mtm: MainThreadMarker) {
        let app = NSApplication::sharedApplication(mtm);
        let _ = app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Regular);
        self.window.makeKeyAndOrderFront(None);
        app.activate();
    }

    /// Switches to the General Settings tab inside the main window.
    pub fn select_preferences_tab(&self) {
        self.tab_view.selectTabViewItemAtIndex(1);
    }

    /// Reads the draft controls before an expert save.
    pub fn expert_values(
        &self,
    ) -> Result<crate::app::ExpertConfigDraft, crate::app::SettingsError> {
        self.expert_form.values()
    }

    /// Updates the save control from the direct port-availability check.
    pub fn refresh_expert_save_controls(&self, strings: &Strings) {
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

// `qa/macos-usability-protocol.md` is the manual acceptance gate for rendered behavior.
