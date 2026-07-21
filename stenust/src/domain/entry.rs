#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordCategory {
    Verb,
    Noun,
    Adjective,
    Adverb,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub steno: String,
    pub translation: String,
}

impl Entry {
    pub fn new(steno: impl Into<String>, translation: impl Into<String>) -> Self {
        Self {
            steno: steno.into(),
            translation: translation.into(),
        }
    }
}

pub fn quote(value: &str) -> String {
    serde_json::Value::String(value.to_string()).to_string()
}
