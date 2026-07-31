use crate::app::text_input::EditOp;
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
    EditInput(EditOp),
    ToggleField,
    AdvanceFlexao,
    SkipFlexao,
    PreviousFlexao,
    AdvanceFeminino,
    SkipFeminino,
    PreviousFeminino,
    AdvanceConjugacao,
    SkipConjugacao,
    PreviousConjugacao,
    PreviousSuggestion,
    NextSuggestion,
    ConfirmEntry,
    StartSearch,
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    Cancel,
}
