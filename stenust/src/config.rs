use color_eyre::Result;
use serde::Deserialize;
use std::path::{Path, PathBuf};

use crate::domain::conjugation::{ConjugationError, ConjugationTable, FlexaoSlot};
use crate::domain::steno::StenoForm;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub dictionary: String,
    #[serde(default)]
    pub busca_forma_reduzida: bool,
    #[serde(default)]
    pub conjugacao: ConjugacaoConfig,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct ConjugacaoConfig {
    #[serde(default)]
    pub flexao: Vec<FlexaoConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(
    untagged,
    expecting = "palavra deve ser uma string ou uma lista de strings"
)]
pub enum PalavraTemplate {
    Uma(String),
    Varias(Vec<String>),
}

impl PalavraTemplate {
    pub fn templates(&self) -> Vec<String> {
        match self {
            Self::Uma(template) => vec![template.clone()],
            Self::Varias(templates) => templates.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FlexaoConfig {
    #[serde(default = "default_true")]
    pub habilitado: bool,
    pub nome: String,
    pub palavra: PalavraTemplate,
    pub esteno: String,
}

fn default_true() -> bool {
    true
}

pub fn resolve_conjugation_table(config: &Config) -> Result<ConjugationTable, ConjugationError> {
    if config.conjugacao.flexao.is_empty() {
        return Ok(ConjugationTable::default());
    }
    let slots = config
        .conjugacao
        .flexao
        .iter()
        .filter(|f| f.habilitado)
        .map(|f| FlexaoSlot {
            name: f.nome.clone(),
            word_templates: f.palavra.templates(),
            steno_template: f.esteno.clone(),
        })
        .collect();
    let table = ConjugationTable { slots };
    table.validate()?;
    Ok(table)
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("stenust").join("config.toml"))
    }

    pub fn parse(toml: &str) -> Result<Self> {
        Ok(toml::from_str(toml)?)
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        Self::parse(&std::fs::read_to_string(path)?)
    }

    pub fn search_steno_form(&self) -> StenoForm {
        if self.busca_forma_reduzida {
            StenoForm::Reduced
        } else {
            StenoForm::Canonical
        }
    }

    pub fn load() -> Result<Self> {
        match Self::path() {
            Some(path) => Self::load_from(&path),
            None => Ok(Self::default()),
        }
    }
}

pub fn resolve_dictionary_path(arg: Option<String>, config: &Config) -> Option<PathBuf> {
    let raw = arg
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            let configured = config.dictionary.trim();
            (!configured.is_empty()).then(|| configured.to_string())
        })?;

    Some(expand_home(&raw))
}

fn expand_home(raw: &str) -> PathBuf {
    let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) else {
        return PathBuf::from(raw);
    };

    match dirs::home_dir() {
        Some(home) => home.join(rest),
        None => PathBuf::from(raw),
    }
}
