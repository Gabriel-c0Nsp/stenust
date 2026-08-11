use std::collections::HashSet;

use crate::domain::steno::{add_asterisk, canonicalize_stroke};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlexaoSlot {
    pub name: String,
    pub word_templates: Vec<String>,
    pub steno_template: String,
}

impl FlexaoSlot {
    pub fn new(
        name: impl Into<String>,
        word_template: impl Into<String>,
        steno_template: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            word_templates: vec![word_template.into()],
            steno_template: steno_template.into(),
        }
    }

    pub fn with_alternatives(
        name: impl Into<String>,
        word_templates: &[&str],
        steno_template: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            word_templates: word_templates
                .iter()
                .map(|template| template.to_string())
                .collect(),
            steno_template: steno_template.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConjugationTable {
    pub slots: Vec<FlexaoSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flexao {
    pub slot: String,
    pub words: Vec<String>,
    pub steno: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConjugationError {
    DuplicateSlot(String),
    MissingRoot(String),
}

pub fn conjugate(table: &ConjugationTable, raiz_word: &str, raiz_steno: &str) -> Vec<Flexao> {
    table
        .slots
        .iter()
        .map(|slot| Flexao {
            slot: slot.name.clone(),
            words: slot
                .word_templates
                .iter()
                .map(|template| expand_word(template, raiz_word))
                .collect(),
            steno: expand_steno(&slot.steno_template, raiz_steno),
        })
        .collect()
}

fn expand_word(template: &str, raiz_word: &str) -> String {
    let (Some(open), Some(close)) = (template.find('{'), template.find('}')) else {
        return template.to_string();
    };
    if open >= close {
        return template.to_string();
    }
    let inside = &template[open + 1..close];
    let carets = inside.chars().take_while(|c| *c == '^').count();
    let trimmed = strip_last_chars(raiz_word, carets);
    format!("{}{}{}", &template[..open], trimmed, &template[close + 1..])
}

fn strip_last_chars(word: &str, n: usize) -> String {
    let keep = word.chars().count().saturating_sub(n);
    word.chars().take(keep).collect()
}

fn expand_steno(template: &str, raiz_steno: &str) -> String {
    let mut parts = template.splitn(2, '/');
    let first = parts.next().unwrap_or("");
    let head = if first.starts_with('*') {
        add_asterisk(raiz_steno)
    } else {
        canonicalize_stroke(raiz_steno)
    };
    match parts.next() {
        Some(rest) => format!("{head}/{rest}"),
        None => head,
    }
}

fn has_root(template: &str) -> bool {
    if let (Some(open), Some(close)) = (template.find('{'), template.find('}'))
        && open < close
    {
        return template[open + 1..close].trim_start_matches('^') == "raiz";
    }
    false
}

impl ConjugationTable {
    pub fn validate(&self) -> Result<(), ConjugationError> {
        let mut seen = HashSet::new();
        for slot in &self.slots {
            if !seen.insert(slot.name.as_str()) {
                return Err(ConjugationError::DuplicateSlot(slot.name.clone()));
            }
            let word_ok = !slot.word_templates.is_empty()
                && slot
                    .word_templates
                    .iter()
                    .all(|template| has_root(template));
            if !word_ok || !has_root(&slot.steno_template) {
                return Err(ConjugationError::MissingRoot(slot.name.clone()));
            }
        }
        Ok(())
    }
}

impl Default for ConjugationTable {
    fn default() -> Self {
        Self {
            slots: vec![
                FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
                FlexaoSlot::new("presente_ele", "{^raiz}a", "*{raiz}"),
                FlexaoSlot::new("infinitivo", "{^raiz}ar", "{raiz}/AR"),
                FlexaoSlot::with_alternatives(
                    "gerundio",
                    &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"],
                    "{raiz}/*D",
                ),
                FlexaoSlot::new("preterito_eu", "{^raiz}ei", "{raiz}/*EU"),
                FlexaoSlot::new("preterito_ele", "{^raiz}ou", "{raiz}/O*U"),
                FlexaoSlot::new("futuro_ele", "{^raiz}ará", "{raiz}/RA*"),
                FlexaoSlot::new("futuro_eles", "{^raiz}arão", "{raiz}/RAO"),
                FlexaoSlot::new("futuro_preterito", "{^raiz}aria", "{raiz}/RAEU"),
                FlexaoSlot::new("mais_que_perfeito", "{^raiz}ara", "{raiz}/A*R"),
                FlexaoSlot::new("imperfeito_subjuntivo", "{^raiz}asse", "{raiz}/AZ"),
                FlexaoSlot::new("presente_eles", "{^raiz}am", "{raiz}/A*BG"),
                FlexaoSlot::new("subjuntivo_eles", "{^raiz}em", "{raiz}/*EBG"),
            ],
        }
    }
}
