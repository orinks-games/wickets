//! Placeholders renamed on their way into the template.
//!
//! The extractor names a placeholder after the code that fills it, and the
//! translator in the engine reads meaning into some names: `{control_name}`
//! is a key that stays as it is, `{place}` and `{route}` are names on a map.
//! In Wicket's those hold words with a translation ("the Up arrow", "on the
//! left", "from the bakery to the laundromat"), which stayed in English
//! inside a translated line. A plain name lets them translate.

use std::collections::HashSet;

use hearken_l10n_tools::{extract, Entry, Project};

/// The extractor's name and the template's, without their numbers:
/// `{control_name2}` becomes `{button2}`.
const RENAMED: &[(&str, &str)] = &[
    ("control_name", "button"),
    ("control_prompt", "button_prompt"),
    ("place", "spot"),
    ("place_words", "spot_words"),
    ("where_words", "spot_words"),
    ("where_at", "spot_at"),
    ("where_is", "spot_is"),
    ("where_line", "spot_line"),
    ("route", "path"),
    ("route_list", "path_list"),
    ("exit_words", "door_words"),
    ("describe_station", "describe_spot"),
    ("category_state", "category_now"),
];

/// `text` with its placeholders renamed.
pub fn rename(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        out.push('{');
        let end = after
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(after.len());
        let (hole, tail) = after.split_at(end);
        let stem = hole.trim_end_matches(|c: char| c.is_ascii_digit());
        match RENAMED.iter().find(|(old, _)| *old == stem) {
            Some((_, new)) => {
                out.push_str(new);
                out.push_str(&hole[stem.len()..]);
            }
            None => out.push_str(hole),
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// `project` with its lines already extracted and their placeholders
/// renamed.
pub fn settled(project: Project) -> Result<Project, String> {
    let mut seen = HashSet::new();
    let entries = extract::template(&project)?
        .into_iter()
        .map(|entry| Entry {
            msgid: rename(&entry.msgid),
            comments: entry.comments.iter().map(|c| rename(c)).collect(),
            ..entry
        })
        .filter(|entry| seen.insert(entry.msgid.clone()))
        .collect();
    Ok(Project {
        sources: Vec::new(),
        entries,
        exclude: project.exclude.iter().map(|line| rename(line)).collect(),
        ..project
    })
}

#[cfg(test)]
mod tests {
    use super::rename;

    #[test]
    fn placeholders_keep_their_numbers_and_the_rest_of_the_line() {
        assert_eq!(
            rename("{sentence_start} and {control_name} choose what {control_name2} does."),
            "{sentence_start} and {button} choose what {button2} does."
        );
        assert_eq!(
            rename("Dog {place}. {places} more"),
            "Dog {spot}. {places} more"
        );
        assert_eq!(
            rename("{n:one|few} {route_list}"),
            "{n:one|few} {path_list}"
        );
        assert_eq!(rename("An open { brace"), "An open { brace");
    }
}
