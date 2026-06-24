use crate::domain::dictionary::Dictionary;
use crate::domain::entry::Entry;

pub fn search_by_steno<'a>(_dictionary: &'a Dictionary, _query: &str) -> Vec<&'a Entry> {
    todo!("RF-03.1: filter entries whose steno matches the query")
}

pub fn search_by_translation<'a>(_dictionary: &'a Dictionary, _query: &str) -> Vec<&'a Entry> {
    todo!("RF-03.2: filter entries whose translation matches the query")
}
