//! Native save and alert dialogs for macOS.
//!
//! What: wrappers for `NSSavePanel` and `NSAlert`.
//! Why: diagnostics export and recovery guidance use familiar macOS panels;
//!      media-folder selection remains unavailable until its access model is approved.

use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAlert, NSAlertStyle, NSButton, NSModalResponseCancel, NSModalResponseOK, NSOpenPanel,
    NSSavePanel,
};
use objc2_foundation::NSString;

/// Prompts the user to select one or more media folders using a native `NSOpenPanel`.
pub fn pick_media_folders(mtm: MainThreadMarker, prompt_title: &str) -> Vec<PathBuf> {
    let panel = NSOpenPanel::openPanel(mtm);
    let title = NSString::from_str(prompt_title);
    panel.setMessage(Some(&title));
    panel.setCanChooseDirectories(true);
    panel.setCanChooseFiles(false);
    panel.setAllowsMultipleSelection(true);
    panel.setResolvesAliases(true);

    if panel.runModal() != NSModalResponseOK {
        return Vec::new();
    }

    let urls = panel.URLs();
    let mut selected = Vec::new();
    for url in urls.iter() {
        if let Some(path_str) = url.path() {
            selected.push(PathBuf::from(path_str.to_string()));
        }
    }
    selected
}

/// Prompts the user to save a file with a suggested filename using `NSSavePanel`.
pub fn pick_save_file(
    mtm: MainThreadMarker,
    prompt_title: &str,
    default_name: &str,
) -> Option<PathBuf> {
    let panel = NSSavePanel::savePanel(mtm);
    let title = NSString::from_str(prompt_title);
    let name = NSString::from_str(default_name);
    panel.setMessage(Some(&title));
    panel.setNameFieldStringValue(&name);
    panel.setCanCreateDirectories(true);

    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    panel
        .URL()
        .and_then(|url| url.path())
        .map(|p| PathBuf::from(p.to_string()))
}

/// Shows a native informational or alert dialog.
pub fn show_alert(mtm: MainThreadMarker, title: &str, message: &str, style: NSAlertStyle) {
    let alert = NSAlert::new(mtm);
    let title = NSString::from_str(title);
    let message = NSString::from_str(message);
    alert.setMessageText(&title);
    alert.setInformativeText(&message);
    alert.setAlertStyle(style);
    alert.runModal();
}

/// Shows a native confirmation dialog with confirm and cancel buttons.
///
/// The buttons carry the codes of a panel, so that the answer of the dialog
/// is `NSModalResponseOK` when the user confirms and `NSModalResponseCancel`
/// when the user does not.
///
/// Returns `true` if the user clicked the confirm button.
pub fn ask_confirmation(
    mtm: MainThreadMarker,
    title: &str,
    message: &str,
    confirm_label: &str,
    cancel_label: &str,
) -> bool {
    let alert = NSAlert::new(mtm);
    let title_str = NSString::from_str(title);
    let message_str = NSString::from_str(message);
    let confirm_str = NSString::from_str(confirm_label);
    let cancel_str = NSString::from_str(cancel_label);

    alert.setMessageText(&title_str);
    alert.setInformativeText(&message_str);
    alert.setAlertStyle(NSAlertStyle::Warning);
    let confirm = alert.addButtonWithTitle(&confirm_str);
    let cancel = alert.addButtonWithTitle(&cancel_str);
    tag_buttons(&confirm, &cancel);

    alert.runModal() == NSModalResponseOK
}

/// Shows a native confirmation dialog for a destructive action.
///
/// The safe button is the default button of the dialog: it carries the
/// Return character as its key equivalent, so that a blind Return never
/// carries out the destructive action. The destructive button carries no key
/// equivalent at all. The buttons carry the codes of a panel, so that the
/// answer of the dialog is `NSModalResponseOK` when the user confirms and
/// `NSModalResponseCancel` when the user does not.
///
/// Returns `true` if the user confirmed the destructive action.
pub fn ask_destructive_confirmation(
    mtm: MainThreadMarker,
    title: &str,
    message: &str,
    destructive_label: &str,
    cancel_label: &str,
) -> bool {
    let alert = NSAlert::new(mtm);
    let title_str = NSString::from_str(title);
    let message_str = NSString::from_str(message);
    let destructive_str = NSString::from_str(destructive_label);
    let cancel_str = NSString::from_str(cancel_label);

    alert.setMessageText(&title_str);
    alert.setInformativeText(&message_str);
    alert.setAlertStyle(NSAlertStyle::Warning);
    let destructive = alert.addButtonWithTitle(&destructive_str);
    let cancel = alert.addButtonWithTitle(&cancel_str);
    // The safe button acts as the default button of the dialog; the
    // destructive one answers no key at all.
    destructive.setKeyEquivalent(&NSString::from_str(""));
    cancel.setKeyEquivalent(&NSString::from_str("\r"));
    tag_buttons(&destructive, &cancel);

    alert.runModal() == NSModalResponseOK
}

/// Confirms a configuration write, with the first Cancel button as the default.
pub fn confirm_expert_save(
    mtm: MainThreadMarker,
    title: &str,
    message: &str,
    cancel_label: &str,
    save_label: &str,
) -> bool {
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(message));
    alert.setAlertStyle(NSAlertStyle::Warning);
    let cancel = alert.addButtonWithTitle(&NSString::from_str(cancel_label));
    let save = alert.addButtonWithTitle(&NSString::from_str(save_label));
    tag_buttons(&save, &cancel);

    alert.runModal() == NSModalResponseOK
}

/// Gives the buttons of an alert the codes of a panel.
///
/// The tag of a button is the answer of the alert when the user clicks it,
/// so that the answer of a dialog reads like the answer of a panel.
fn tag_buttons(confirm: &Retained<NSButton>, cancel: &Retained<NSButton>) {
    confirm.setTag(NSModalResponseOK);
    cancel.setTag(NSModalResponseCancel);
}
