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
    todo!("RF-02: flag when `steno` already maps to a different translation")
}

pub fn detect_conflicts(dictionary: &Dictionary, candidates: &[Entry]) -> Vec<Conflict> {
    todo!("RF-01.6: scan a batch of candidate entries (verb flexões included) for conflicts")
}
