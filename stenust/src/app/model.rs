use crate::app::text_input::TextInput;
use crate::domain::conflict::Conflict;
use crate::domain::dictionary::Dictionary;
use crate::domain::entry::{Entry, WordCategory};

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
    pub flexao_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchState {
    pub query: TextInput,
    pub results: Vec<usize>,
    pub scroll: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AppFlow {
    #[default]
    Browsing,
    AddMenu {
        selection: usize,
    },
    AddingEntry(AddEntryState),
    ReviewingBatch {
        selection: usize,
        category: Option<WordCategory>,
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
}
