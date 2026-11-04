use crate::domain::dictionary::Dictionary;
use crate::domain::entry::Entry;
use crate::domain::steno::StenoForm;

fn fold_char(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' | 'è' => 'e',
        'í' | 'ì' | 'î' => 'i',
        'ó' | 'ô' | 'õ' | 'ò' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        other => other,
    }
}

fn has_diacritics(text: &str) -> bool {
    text.to_lowercase().chars().any(|c| fold_char(c) != c)
}

fn normalize(text: &str, fold: bool) -> String {
    let lowered = text.to_lowercase();
    if fold {
        lowered.chars().map(fold_char).collect()
    } else {
        lowered
    }
}

pub fn matches(haystack: &str, query: &str) -> bool {
    let query = query.trim_end();
    let fold = !has_diacritics(query);
    normalize(haystack, fold).contains(&normalize(query, fold))
}

pub fn search_by_steno<'a>(dictionary: &'a Dictionary, query: &str) -> Vec<&'a Entry> {
    dictionary
        .entries()
        .iter()
        .filter(|entry| matches(&entry.steno, query))
        .collect()
}

pub fn search_by_translation<'a>(dictionary: &'a Dictionary, query: &str) -> Vec<&'a Entry> {
    dictionary
        .entries()
        .iter()
        .filter(|entry| matches(&entry.translation, query))
        .collect()
}

pub fn search(dictionary: &Dictionary, query: &str, form: StenoForm) -> Vec<usize> {
    dictionary
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            matches(&form.display(&entry.steno), query) || matches(&entry.translation, query)
        })
        .map(|(index, _)| index)
        .collect()
}
