//! The folders of the overview and the folder the user chose.
//!
//! What: the state of the folder picker of the overview — the folders it
//!       shows and the position of the one the user chose — as logic that
//!       needs no window.
//! Why: the overview refreshes itself every second. A refresh that forgets
//!      the choice sends the user back to the first folder, and "Remove
//!      folder" then removes a folder the user never chose (GitHub issue
//!      #13, audit A-01; `UX-004`, `UX-019`).
//! Example: a refresh with the same folders keeps the chosen folder
//!          chosen, and the removal acts on that folder.
//!
//! **Who is the truth.** The picker of the system is the truth about what
//! the user chose; [`RootSelection::choose`] records that choice, and
//! [`RootSelection::set_folders`] keeps it across a refresh. The folders
//! themselves are the truth of the configuration of the server.

use crate::app::ConfiguredRoot;

/// The name the user knows a folder by.
///
/// The name of the configuration is the name the user gave the folder. A
/// folder that is not in the configuration — a folder that was removed in
/// the meantime, for example — is named after the last part of its path, so
/// that a dialog never shows an empty name.
pub fn folder_name(roots: &[ConfiguredRoot], path: &str) -> String {
    let configured = roots
        .iter()
        .find(|root| root.path == path)
        .map(|root| root.name.trim())
        .filter(|name| !name.is_empty());
    if let Some(name) = configured {
        return name.to_owned();
    }
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(path)
        .to_owned()
}

/// One folder the picker of the overview shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootItem {
    /// The path of the folder — the identity of the folder in the library.
    pub path: String,
    /// The title the picker shows for the folder.
    pub title: String,
}

/// The folders of the picker of the overview and the choice of the user.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RootSelection {
    /// The folders of the picker, in the order the picker shows them.
    items: Vec<RootItem>,
    /// The position of the folder the user chose.
    chosen: Option<usize>,
}

impl RootSelection {
    /// A picker that shows no folder.
    pub fn new() -> Self {
        Self::default()
    }

    /// The folders of the picker, in the order the picker shows them.
    pub fn items(&self) -> &[RootItem] {
        &self.items
    }

    /// The position of the folder the user chose; `None` when the picker
    /// shows no folder.
    pub fn chosen_index(&self) -> Option<usize> {
        self.chosen
    }

    /// The path of the folder the user chose; `None` when the picker shows
    /// no folder.
    pub fn chosen_path(&self) -> Option<&str> {
        let index = self.chosen?;
        self.path_at(index)
    }

    /// The path of the folder at the given position of the picker.
    pub fn path_at(&self, index: usize) -> Option<&str> {
        self.items.get(index).map(|item| item.path.as_str())
    }

    /// Records the folder the user chose in the picker.
    ///
    /// The picker of the system reports the choice as a position in its
    /// list. A position that is not in the list means that no folder is
    /// chosen.
    pub fn choose(&mut self, index: Option<usize>) {
        self.chosen = index.filter(|position| *position < self.items.len());
    }

    /// Shows the given folders and keeps the choice where it is possible.
    ///
    /// The answer is `true` when the folders changed and the picker of the
    /// system must be built again. A refresh that changes nothing answers
    /// `false` and leaves the picker and the choice of the user alone — this
    /// is what keeps the choice across the refresh of every second.
    ///
    /// A rebuild follows the folder the user chose to its new position, so
    /// that a folder that was added above it does not move the choice. A
    /// folder that is gone leaves the picker on the first folder, which is
    /// what the picker of the system shows when it is built again.
    pub fn set_folders(&mut self, items: &[RootItem]) -> bool {
        if self.items.as_slice() == items {
            return false;
        }
        let chosen_path = self.chosen_path().map(str::to_owned);
        self.items = items.to_vec();
        // A folder that is gone leaves the picker on the first folder, which
        // is what the picker of the system shows when it is built again.
        let first = (!self.items.is_empty()).then_some(0);
        self.chosen = chosen_path
            .and_then(|path| items.iter().position(|item| item.path == path))
            .or(first);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{folder_name, RootItem, RootSelection};
    use crate::app::ConfiguredRoot;

    /// The folders of a library of three folders.
    fn folders() -> Vec<RootItem> {
        let paths = ["/movies", "/music", "/photos"];
        paths.into_iter().map(item).collect()
    }

    /// The folders of the configuration of a library.
    fn configured() -> Vec<ConfiguredRoot> {
        let folders = [("Films", "/movies"), ("Music", "/music")];
        folders.into_iter().map(root).collect()
    }

    fn item(path: &str) -> RootItem {
        RootItem {
            path: path.to_owned(),
            title: path.to_owned(),
        }
    }

    fn root(entry: (&str, &str)) -> ConfiguredRoot {
        ConfiguredRoot {
            name: entry.0.to_owned(),
            path: entry.1.to_owned(),
        }
    }

    /// The dialog names the folder the user chose.
    #[test]
    fn a_dialog_names_the_folder_the_user_chose() {
        let roots = configured();
        assert_eq!(folder_name(&roots, "/music"), "Music");
    }

    /// A folder that is not in the configuration is named after its path.
    #[test]
    fn a_folder_outside_the_configuration_is_named_after_its_path() {
        let roots = configured();
        assert_eq!(folder_name(&roots, "/photos"), "photos");
        assert_eq!(folder_name(&roots, "/"), "/");
    }

    /// The picker shows the first folder when it is built for the first time.
    #[test]
    fn a_new_picker_shows_the_first_folder() {
        let mut selection = RootSelection::new();
        assert!(selection.set_folders(&folders()));
        assert_eq!(selection.chosen_index(), Some(0));
        assert_eq!(selection.chosen_path(), Some("/movies"));
    }

    /// A refresh that changes nothing keeps the folder the user chose.
    ///
    /// This is the defect of GitHub issue #13: the picker was built again on
    /// every refresh, so the choice fell back to the first folder and the
    /// removal removed a folder the user never chose.
    #[test]
    fn refresh_preserves_selected_root_and_removing_it_leaves_first_root_untouched() {
        let mut selection = RootSelection::new();
        selection.set_folders(&folders());

        // The user chooses the second folder of the picker.
        selection.choose(Some(1));
        assert_eq!(selection.chosen_path(), Some("/music"));

        // The timer of the overview refreshes the folders every second.
        assert!(
            !selection.set_folders(&folders()),
            "a refresh that changes nothing must not build the picker again"
        );
        assert_eq!(
            selection.chosen_path(),
            Some("/music"),
            "the choice of the user must survive the refresh"
        );

        // The removal acts on the folder the user chose, not on the first one.
        let removed = selection.chosen_path().expect("a folder is chosen");
        assert_eq!(removed, "/music");

        // The configuration of the server keeps the other folders.
        let remaining: Vec<RootItem> = folders()
            .into_iter()
            .filter(|folder| folder.path != removed)
            .collect();
        assert!(selection.set_folders(&remaining));
        assert_eq!(
            selection
                .items()
                .iter()
                .map(|folder| folder.path.as_str())
                .collect::<Vec<_>>(),
            vec!["/movies", "/photos"],
            "the first folder must be untouched and the removed one gone"
        );
        assert_eq!(
            selection.chosen_path(),
            Some("/movies"),
            "the picker shows the first folder when the chosen one is gone"
        );
    }

    /// The check above is able to fail.
    ///
    /// A picker that forgets the choice on every refresh — the behaviour of
    /// the defect — removes the first folder instead of the chosen one.
    #[test]
    fn a_picker_that_forgets_the_choice_would_remove_the_first_folder() {
        let mut selection = RootSelection::new();
        selection.set_folders(&folders());
        selection.choose(Some(1));

        // The behaviour of the defect: the picker was built from scratch on
        // every refresh, so the choice fell back to the first folder.
        let mut forgotten = RootSelection::new();
        forgotten.set_folders(&folders());
        assert_eq!(
            forgotten.chosen_path(),
            Some("/movies"),
            "a picker that is built again loses the choice"
        );
        assert_ne!(
            forgotten.chosen_path(),
            selection.chosen_path(),
            "the two pickers must differ, or the check above proves nothing"
        );
    }

    /// A folder that is added above the chosen one does not move the choice.
    #[test]
    fn a_folder_added_above_the_chosen_one_keeps_the_choice() {
        let mut selection = RootSelection::new();
        selection.set_folders(&folders());
        selection.choose(Some(2));

        let mut extended = folders();
        extended.insert(0, item("/books"));
        assert!(selection.set_folders(&extended));
        assert_eq!(
            selection.chosen_path(),
            Some("/photos"),
            "the choice follows the folder, not the place"
        );
        assert_eq!(selection.chosen_index(), Some(3));
    }

    /// A position that is not in the list means that no folder is chosen.
    #[test]
    fn a_position_outside_the_list_means_no_choice() {
        let mut selection = RootSelection::new();
        selection.set_folders(&folders());
        selection.choose(Some(9));
        assert_eq!(selection.chosen_path(), None);
        assert_eq!(selection.chosen_index(), None);
    }

    /// An empty library leaves the picker without a choice.
    #[test]
    fn an_empty_library_leaves_the_picker_without_a_choice() {
        let mut selection = RootSelection::new();
        selection.set_folders(&folders());
        selection.choose(Some(1));
        assert!(selection.set_folders(&[]));
        assert_eq!(selection.chosen_path(), None);
        assert_eq!(selection.path_at(0), None);
    }
}
