use crate::domain::entry::Entry;
use color_eyre::Result;
use color_eyre::eyre::eyre;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dictionary {
    entries: Vec<Entry>,
    path: Option<PathBuf>,
}

impl Dictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_pairs<I, S>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (S, S)>,
        S: Into<String>,
    {
        let mut dictionary = Self::new();
        for (steno, translation) in pairs {
            dictionary.insert(steno, translation);
        }
        dictionary
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn get(&self, steno: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.steno == steno)
            .map(|entry| entry.translation.as_str())
    }

    pub fn line_of(&self, steno: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| entry.steno == steno)
            .map(|index| index + 2)
    }

    pub fn insert(&mut self, steno: impl Into<String>, translation: impl Into<String>) {
        let steno = steno.into();
        let translation = translation.into();
        match self.entries.iter_mut().find(|entry| entry.steno == steno) {
            Some(existing) => existing.translation = translation,
            None => self.entries.push(Entry::new(steno, translation)),
        }
    }

    pub fn from_json(json: &str) -> Result<Self> {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(json)?;
        let mut dictionary = Self::new();
        for (steno, value) in parsed {
            let translation = value
                .as_str()
                .ok_or_else(|| eyre!("a entrada \"{steno}\" nao mapeia para uma string"))?;
            dictionary.entries.push(Entry::new(steno, translation));
        }
        Ok(dictionary)
    }

    pub fn to_json(&self) -> String {
        let mut json = String::from("{\n");
        let last = self.entries.len().saturating_sub(1);
        for (index, entry) in self.entries.iter().enumerate() {
            json.push_str(&quote(&entry.steno));
            json.push_str(": ");
            json.push_str(&quote(&entry.translation));
            if index < last {
                json.push(',');
            }
            json.push('\n');
        }
        json.push_str("}\n");
        json
    }

    pub fn load(_path: &Path) -> Result<Self> {
        todo!("RF-05: load a dictionary file from disk")
    }

    pub fn save(&self) -> Result<()> {
        todo!("RNF-03: persist to self.path with an atomic write")
    }

    pub fn save_to(&self, _path: &Path) -> Result<()> {
        todo!("RNF-03: atomic write (temp file then rename) to the given path")
    }
}

fn quote(value: &str) -> String {
    serde_json::Value::String(value.to_string()).to_string()
}
