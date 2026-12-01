//! CLI option error messages.
//!
//! What: identifies misspelled options and suggests a nearby valid spelling.
//! Why: usage errors should be clear before any command runs.
//! Example: `--jsn` suggests `--json`.

/// Reports an unknown option and suggests a nearby valid spelling.
pub(super) fn unknown_option(option: &str) -> String {
    const OPTIONS: &[&str] = &[
        "--config",
        "--port",
        "--force",
        "--dry-run",
        "--system",
        "--unredacted",
        "--export",
        "--json",
        "--expert",
        "--apply",
        "--help",
        "--version",
    ];
    let nearest = OPTIONS
        .iter()
        .copied()
        .min_by_key(|candidate| edit_distance(option, candidate));
    match nearest.filter(|candidate| edit_distance(option, candidate) <= 3) {
        Some(candidate) => format!("unknown option \"{option}\"; did you mean \"{candidate}\"?"),
        None => format!("unknown option \"{option}\""),
    }
}

/// Computes an edit distance for a short command-line option.
fn edit_distance(left: &str, right: &str) -> usize {
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    for (row, left_byte) in left.bytes().enumerate() {
        let mut current = vec![row + 1];
        for (column, right_byte) in right.bytes().enumerate() {
            current.push(
                (previous[column + 1] + 1)
                    .min(current[column] + 1)
                    .min(previous[column] + usize::from(left_byte != right_byte)),
            );
        }
        previous = current;
    }
    previous[right.len()]
}
