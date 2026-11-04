use crate::app::text_input::TextInput;
use crate::domain::conflict::Conflict;
use crate::domain::conjugation::{ConjugationTable, Flexao};
use crate::domain::dictionary::Dictionary;
use crate::domain::entry::{Entry, WordCategory};
use crate::domain::steno::StenoForm;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RunningState {
    #[default]
    Running,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AddField {
    #[default]
    Steno,
    Translation,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddEntryState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub category: Option<WordCategory>,
    pub focused: AddField,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PluralState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub steno_candidates: Vec<String>,
    pub word_candidates: Vec<String>,
    pub steno_index: usize,
    pub word_index: usize,
    pub focused: AddField,
    pub category: Option<WordCategory>,
    pub base: (String, String),
    pub next_singular: Option<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FeminineState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub focused: AddField,
    pub base: (String, String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchState {
    pub query: TextInput,
    pub results: Vec<usize>,
    pub scroll: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConjugationState {
    pub flexoes: Vec<Flexao>,
    pub index: usize,
    pub decided: Vec<Option<Entry>>,
    pub steno: TextInput,
    pub translation: TextInput,
    pub word_candidates: Vec<String>,
    pub word_index: usize,
    pub focused: AddField,
    pub raiz_word: String,
    pub raiz_steno: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbStep<'a> {
    Flexao(&'a Flexao),
    Substantivacao,
    PluralSubstantivacao,
}

impl ConjugationState {
    pub fn total_steps(&self) -> usize {
        self.flexoes.len() + 2
    }

    pub fn current_step(&self) -> Option<VerbStep<'_>> {
        let flexoes = self.flexoes.len();
        match self.index {
            i if i < flexoes => Some(VerbStep::Flexao(&self.flexoes[i])),
            i if i == flexoes => Some(VerbStep::Substantivacao),
            i if i == flexoes + 1 => Some(VerbStep::PluralSubstantivacao),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AppFlow {
    #[default]
    Browsing,
    AddMenu {
        selection: usize,
    },
    AddingEntry(AddEntryState),
    SuggestingPlural(PluralState),
    SuggestingFeminine(FeminineState),
    ConjugatingVerb(ConjugationState),
    ReviewingBatch {
        selection: usize,
        category: Option<WordCategory>,
        scroll: usize,
        verb_raiz: Option<(String, String)>,
    },
    ResolvingConflict,
    Searching(SearchState),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub running_state: RunningState,
    pub dictionary: Dictionary,
    pub flow: AppFlow,
    pub menu_selection: usize,
    pub conflicts: Vec<Conflict>,
    pub pending: Vec<Entry>,
    pub conjugation: ConjugationTable,
    pub steno_form: StenoForm,
}
