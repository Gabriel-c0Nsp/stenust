use crate::domain::entry::WordCategory;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Quit,
    MenuUp,
    MenuDown,
    MenuActivate,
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
