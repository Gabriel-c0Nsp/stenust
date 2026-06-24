use crate::domain::entry::WordCategory;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Quit,
    StartAddEntry,
    InputSteno(String),
    InputTranslation(String),
    SelectCategory(WordCategory),
    AdvanceFlexao,
    SkipFlexao,
    ConfirmEntry,
    StartSearch,
    UpdateSearchQuery(String),
    Cancel,
}
