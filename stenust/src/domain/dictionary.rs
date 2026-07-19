use crate::domain::entry::Entry;
use color_eyre::Result;
use color_eyre::eyre::eyre;
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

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

    pub fn load(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        let mut dictionary = Self::from_json(&json)?;
        dictionary.path = Some(path.to_path_buf());
        Ok(dictionary)
    }

    pub fn open(path: &Path) -> Result<Self> {
        if path.exists() {
            return Self::load(path);
        }
        Ok(Self {
            entries: Vec::new(),
            path: Some(path.to_path_buf()),
        })
    }

    pub fn save(&self) -> Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| eyre!("dicionario sem caminho definido"))?;
        self.save_to(path)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let parent = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        std::fs::create_dir_all(parent)?;

        let mut file = NamedTempFile::new_in(parent)?;
        file.write_all(self.to_json().as_bytes())?;
        file.flush()?;
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    }
}

fn quote(value: &str) -> String {
    serde_json::Value::String(value.to_string()).to_string()
}
