//! The controls that change the server in the native overview.
//!
//! What: builds the button that starts and stops the server, the fields of
//!       the settings, the button that saves them and the button that removes
//!       a shared folder.
//! Why: the overview is the place where the user steers the server, and every
//!      text of these controls comes from a resource file (`UX-020`).
//! Example: the server name field holds the name a client sees in its list.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAccessibility, NSButton, NSPopUpButton};
use objc2_foundation::NSString;

use super::super::super::bridge::MenuTarget;
use super::super::super::icon;
use crate::actions::MenuAction;
use crate::app::{ConfiguredRoot, ServerSettings};
use crate::overview::ServerToggle;
use crate::root_selection::{RootItem, RootSelection};
use crate::text::Strings;

/// The controls of the overview that change the server.
pub(in crate::platform::main_window) struct ServerControls {
    /// The button that starts and stops the server.
    pub(super) toggle: Retained<NSButton>,
    /// The list of the shared folders the user may remove.
    pub(super) folder_picker: Retained<NSPopUpButton>,
    /// The button that reveals the chosen folder in Finder.
    pub(super) reveal_folder: Retained<NSButton>,
    /// The button that removes the chosen folder.
    pub(super) remove_folder: Retained<NSButton>,
    /// The folders of the list and the one the user chose.
    selection: RefCell<RootSelection>,
}

impl ServerControls {
    /// Builds the controls and fills them with the settings of the server.
    pub(super) fn new(
        mtm: MainThreadMarker,
        strings: &Strings,
        target: &MenuTarget,
        settings: &ServerSettings,
    ) -> Self {
        let toggle = button(mtm, strings, "", MenuAction::StartServer, target);
        let folder_picker = NSPopUpButton::new(mtm);
        folder_picker.setAccessibilityLabel(Some(&NSString::from_str(
            strings.text("overview.accessibility.folders"),
        )));
        let reveal_folder = button(
            mtm,
            strings,
            strings.text("overview.reveal_folder"),
            MenuAction::RevealSelectedFolder,
            target,
        );
        let remove_folder = button(
            mtm,
            strings,
            strings.text("overview.remove_folder"),
            MenuAction::RemoveMediaFolder,
            target,
        );
        let controls = Self {
            toggle,
            folder_picker,
            reveal_folder,
            remove_folder,
            selection: RefCell::new(RootSelection::new()),
        };
        controls.set_roots(strings, &settings.roots);
        controls
    }

    /// Shows the control that starts or stops the server.
    pub(in crate::platform::main_window) fn set_toggle(
        &self,
        strings: &Strings,
        toggle: ServerToggle,
        target: &MenuTarget,
    ) {
        self.toggle
            .setTitle(&NSString::from_str(strings.text(toggle.title_key)));
        let img = icon::action_image_of(&toggle.action);
        target.configure_push_button(&self.toggle, img.as_deref());
        target.button_action(&self.toggle, toggle.action);
        self.toggle.setEnabled(toggle.enabled);
    }

    /// Fills the list of the shared folders.
    ///
    /// The list holds the name and path hint of every folder.
    ///
    /// A refresh that changes nothing leaves the list of the system alone, so
    /// that the folder the user chose survives the refresh of every second.
    /// A refresh that changes the folders builds the list again and shows the
    /// chosen folder at its new place, so that "Remove folder" always acts on
    /// the folder the user chose and never on the first one (GitHub issue
    /// #13, `UX-004`).
    pub(in crate::platform::main_window) fn set_roots(
        &self,
        strings: &Strings,
        roots: &[ConfiguredRoot],
    ) {
        let items = root_items(strings, roots);
        let mut selection = self.selection.borrow_mut();
        // The list of the system is the truth about the folder the user chose.
        selection.choose(chosen_position(self.folder_picker.indexOfSelectedItem()));
        if selection.set_folders(&items) {
            self.fill_picker(&selection);
        }
        let empty = roots.is_empty();
        self.folder_picker.setEnabled(!empty);
        self.reveal_folder.setEnabled(!empty);
        self.remove_folder.setEnabled(!empty);
    }

    /// The path of the folder the user chose.
    pub(in crate::platform::main_window) fn selected_root(&self) -> Option<String> {
        let index = self.folder_picker.indexOfSelectedItem();
        if index < 0 {
            return None;
        }
        self.selection
            .borrow()
            .path_at(index as usize)
            .map(str::to_owned)
    }

    /// Builds the list of the picker and shows the chosen folder again.
    fn fill_picker(&self, selection: &RootSelection) {
        self.folder_picker.removeAllItems();
        for item in selection.items() {
            self.folder_picker
                .addItemWithTitle(&NSString::from_str(&item.title));
        }
        if let Some(index) = selection.chosen_index() {
            self.folder_picker.selectItemAtIndex(index as isize);
        }
    }
}

/// The folders of the picker, with the title the picker shows for them.
fn root_items(strings: &Strings, roots: &[ConfiguredRoot]) -> Vec<RootItem> {
    roots
        .iter()
        .map(|root| RootItem {
            path: root.path.clone(),
            title: folder_item_label(strings, &root.name, &root.path),
        })
        .collect()
}

/// The position of the folder the user chose, or nothing when there is none.
fn chosen_position(index: isize) -> Option<usize> {
    if index < 0 {
        None
    } else {
        Some(index as usize)
    }
}

/// Builds a button that carries out one action.
fn button(
    mtm: MainThreadMarker,
    strings: &Strings,
    title: &str,
    action: MenuAction,
    target: &MenuTarget,
) -> Retained<NSButton> {
    let button = NSButton::new(mtm);
    button.setTitle(&NSString::from_str(title));
    if let Some(key) = tooltip_key(action) {
        button.setToolTip(Some(&NSString::from_str(strings.text(key))));
    }
    let img = icon::action_image_of(&action);
    target.configure_push_button(&button, img.as_deref());
    target.button_action(&button, action);
    button
}

fn tooltip_key(action: MenuAction) -> Option<&'static str> {
    match action {
        MenuAction::RevealSelectedFolder => Some("overview.tooltip.reveal_folder"),
        MenuAction::RemoveMediaFolder => Some("overview.tooltip.remove_folder"),
        _ => None,
    }
}

/// Formats a folder name and path hint for the picker.
fn folder_item_label(strings: &Strings, name: &str, path: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let display_path = if !home.is_empty() && path.starts_with(&home) {
        format!("~{}", &path[home.len()..])
    } else {
        path.to_owned()
    };
    if display_path == name {
        name.to_owned()
    } else {
        strings.format(
            "overview.folder_item",
            &[("name", name), ("path", &display_path)],
        )
    }
}
