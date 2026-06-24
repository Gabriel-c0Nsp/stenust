#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlexaoSlot {
    pub name: String,
    pub word_ending: String,
    pub steno_template: String,
}

impl FlexaoSlot {
    pub fn new(
        name: impl Into<String>,
        word_ending: impl Into<String>,
        steno_template: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            word_ending: word_ending.into(),
            steno_template: steno_template.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConjugationTable {
    pub infinitive_ending: String,
    pub slots: Vec<FlexaoSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flexao {
    pub slot: String,
    pub word: String,
    pub steno: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConjugationError {
    EmptyInfinitiveEnding,
    EmptySlotName,
    DuplicateSlot(String),
}

impl Default for ConjugationTable {
    fn default() -> Self {
        todo!("RF-06/RNF-04: the single source-of-truth Portuguese conjugation patterns")
    }
}

impl ConjugationTable {
    pub fn validate(&self) -> Result<(), ConjugationError> {
        todo!("RF-06.3: reject inconsistent pattern tables before applying them")
    }
}

pub fn conjugate(_table: &ConjugationTable, _infinitive: &str, _root_steno: &str) -> Vec<Flexao> {
    todo!("RF-01.3/.5: generate word + steno for every flexão slot")
}
