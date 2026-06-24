use crate::domain::conflict::Conflict;
use crate::domain::dictionary::Dictionary;
use crate::domain::entry::WordCategory;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RunningState {
    #[default]
    Running,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddEntryState {
    pub steno: String,
    pub translation: String,
    pub category: Option<WordCategory>,
    pub flexao_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AppFlow {
    #[default]
    Browsing,
    AddMenu { selection: usize },
    AddingEntry(AddEntryState),
    ResolvingConflict,
    Searching,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub running_state: RunningState,
    pub dictionary: Dictionary,
    pub flow: AppFlow,
    pub menu_selection: usize,
    pub search_query: String,
    pub conflicts: Vec<Conflict>,
}
