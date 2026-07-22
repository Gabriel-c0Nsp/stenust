use crate::domain::dictionary::Dictionary;
use crate::domain::entry::Entry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub steno: String,
    pub existing_translation: String,
    pub new_translation: String,
    pub line: usize,
}

pub fn detect_conflict(
    dictionary: &Dictionary,
    steno: &str,
    translation: &str,
) -> Option<Conflict> {
    match dictionary.get(steno) {
        Some(existing) if existing != translation => Some(Conflict {
            steno: steno.to_string(),
            existing_translation: existing.to_string(),
            new_translation: translation.to_string(),
            line: dictionary.line_of(steno).unwrap_or(0),
        }),
        _ => None,
    }
}

pub fn detect_conflicts(dictionary: &Dictionary, candidates: &[Entry]) -> Vec<Conflict> {
    candidates
        .iter()
        .filter_map(|entry| detect_conflict(dictionary, &entry.steno, &entry.translation))
        .collect()
}

pub fn detect_conflict_in(
    dictionary: &Dictionary,
    pending: &[Entry],
    steno: &str,
    translation: &str,
) -> Option<Conflict> {
    if let Some(conflict) = detect_conflict(dictionary, steno, translation) {
        return Some(conflict);
    }
    pending
        .iter()
        .find(|entry| entry.steno == steno && entry.translation != translation)
        .map(|entry| Conflict {
            steno: steno.to_string(),
            existing_translation: entry.translation.clone(),
            new_translation: translation.to_string(),
            line: 0,
        })
}
