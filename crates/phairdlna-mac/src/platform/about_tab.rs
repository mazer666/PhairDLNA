//! About tab for the native Preferences window.
//!
//! What: displays project metadata, version, license, and repository link.
//! Why: provides transparency and quick access to project resources (`UX-004`).

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSTabViewItem, NSTextField, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use phairdlna_core::PROJECT_VERSION;

/// The public GitHub repository URL of PhairDLNA.
pub const REPO_URL: &str = "https://github.com/mazer666/PhairDLNA";

/// Builds the 'About' tab view.
pub fn build_about_tab(
    mtm: MainThreadMarker,
    strings: &crate::text::Strings,
) -> (
    Retained<NSTabViewItem>,
    Vec<(Retained<NSTextField>, NSRect)>,
) {
    let tab = NSTabViewItem::new();
    let tab_title = NSString::from_str(strings.text("prefs.tab_about"));
    tab.setLabel(&tab_title);

    let view = NSView::new(mtm);

    let title_lbl = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.about_title")),
        mtm,
    );
    let title_frame = NSRect::new(NSPoint::new(20.0, 390.0), NSSize::new(560.0, 30.0));
    title_lbl.setFrame(title_frame);
    view.addSubview(&title_lbl);

    let desc_lbl = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.about_desc")),
        mtm,
    );
    let desc_frame = NSRect::new(NSPoint::new(20.0, 320.0), NSSize::new(560.0, 60.0));
    desc_lbl.setFrame(desc_frame);
    view.addSubview(&desc_lbl);

    let ver_str = strings.format("prefs.about_version", &[("version", PROJECT_VERSION)]);
    let ver_lbl = NSTextField::wrappingLabelWithString(&NSString::from_str(&ver_str), mtm);
    let version_frame = NSRect::new(NSPoint::new(20.0, 280.0), NSSize::new(560.0, 24.0));
    ver_lbl.setFrame(version_frame);
    view.addSubview(&ver_lbl);

    let lic_lbl = NSTextField::wrappingLabelWithString(
        &NSString::from_str(strings.text("prefs.about_license")),
        mtm,
    );
    let license_frame = NSRect::new(NSPoint::new(20.0, 240.0), NSSize::new(560.0, 24.0));
    lic_lbl.setFrame(license_frame);
    view.addSubview(&lic_lbl);

    let repo_str = strings.format("prefs.about_repo", &[("url", REPO_URL)]);
    let repo_lbl = NSTextField::wrappingLabelWithString(&NSString::from_str(&repo_str), mtm);
    let repository_frame = NSRect::new(NSPoint::new(20.0, 180.0), NSSize::new(560.0, 48.0));
    repo_lbl.setFrame(repository_frame);
    view.addSubview(&repo_lbl);

    tab.setView(Some(&view));
    (
        tab,
        vec![
            (title_lbl, title_frame),
            (desc_lbl, desc_frame),
            (ver_lbl, version_frame),
            (lic_lbl, license_frame),
            (repo_lbl, repository_frame),
        ],
    )
}
