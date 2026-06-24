use crate::app::message::Message;
use crate::app::model::{AddEntryState, AppFlow, Model, RunningState};
use crate::domain::conflict::detect_conflict;

pub const MENU_LEN: usize = 3;

pub fn update(mut model: Model, message: Message) -> Model {
    match message {
        Message::Quit => model.running_state = RunningState::Done,
        Message::MenuUp => {
            if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + MENU_LEN - 1) % MENU_LEN;
            }
        }
        Message::MenuDown => {
            if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + 1) % MENU_LEN;
            }
        }
        Message::MenuActivate => {
            if model.flow == AppFlow::Browsing {
                match model.menu_selection {
                    0 => model.flow = AppFlow::AddingEntry(AddEntryState::default()),
                    1 => model.flow = AppFlow::Searching,
                    2 => model.running_state = RunningState::Done,
                    _ => {}
                }
            }
        }
        Message::StartAddEntry => model.flow = AppFlow::AddingEntry(AddEntryState::default()),
        Message::StartSearch => model.flow = AppFlow::Searching,
        Message::InputSteno(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.steno = value;
            }
        }
        Message::InputTranslation(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.translation = value;
            }
        }
        Message::SelectCategory(category) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.category = Some(category);
            }
        }
        Message::AdvanceFlexao | Message::SkipFlexao => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.flexao_index += 1;
            }
        }
        Message::ConfirmEntry => {
            if let AppFlow::AddingEntry(ref state) = model.flow {
                let steno = state.steno.clone();
                let translation = state.translation.clone();
                if let Some(conflict) = detect_conflict(&model.dictionary, &steno, &translation) {
                    model.conflicts.push(conflict);
                }
                model.dictionary.insert(steno, translation);
            }
        }
        Message::UpdateSearchQuery(query) => model.search_query = query,
        Message::Cancel => model.flow = AppFlow::Browsing,
    }
    model
}
