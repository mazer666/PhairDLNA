//! Localized choice items for expert settings.
//!
//! What: builds native dropdown choices while retaining custom scan intervals.
//! Why: users need clear options without silently changing an existing value.
//! Example: an uncommon scan interval remains selected as a translated custom item.

use objc2_app_kit::NSPopUpButton;
use objc2_foundation::NSString;

use crate::app::ExpertField;
use crate::text::Strings;

pub(super) fn add_choice_items(
    popup: &NSPopUpButton,
    field: &ExpertField,
    strings: &Strings,
) -> Vec<String> {
    let choices = match field.key {
        "server_symlink_policy" => vec![
            ("skip", "skip"),
            ("follow", "follow"),
            ("index_as_link", "index_as_link"),
        ],
        "transcode_target_audio_codec" => vec![("ac3", "ac3"), ("aac", "aac"), ("mp3", "mp3")],
        "logging_level" => vec![
            ("debug", "debug"),
            ("info", "info"),
            ("warn", "warn"),
            ("error", "error"),
        ],
        "library_scan_schedule" => vec![
            ("manual_only", "manual_only"),
            ("3600", "hourly"),
            ("21600", "six_hours"),
            ("43200", "twelve_hours"),
            ("86400", "daily"),
        ],
        _ => Vec::new(),
    };
    let mut options: Vec<(String, &str)> = choices
        .into_iter()
        .map(|(value, key)| (value.to_owned(), key))
        .collect();
    add_custom_interval(&mut options, field);
    select_choice(popup, field, strings, &options);
    options.into_iter().map(|(value, _)| value).collect()
}

fn add_custom_interval(options: &mut Vec<(String, &str)>, field: &ExpertField) {
    let is_scan = field.key == "library_scan_schedule";
    let known = options.iter().any(|(value, _)| value == &field.value);
    if is_scan && !known {
        options.insert(1, (field.value.clone(), "custom_interval"));
    }
}

fn select_choice(
    popup: &NSPopUpButton,
    field: &ExpertField,
    strings: &Strings,
    options: &[(String, &str)],
) {
    for (index, (value, option)) in options.iter().enumerate() {
        popup.addItemWithTitle(&NSString::from_str(&choice_title(
            field, option, value, strings,
        )));
        if value == &field.value {
            popup.selectItemAtIndex(index as isize);
        }
    }
}

fn choice_title(field: &ExpertField, option: &str, value: &str, strings: &Strings) -> String {
    let key = format!("prefs.expert.{}.option.{}", field.key, option);
    if option == "custom_interval" {
        return strings.format(&key, &[("seconds", value)]);
    }
    strings.text(&key).to_owned()
}
