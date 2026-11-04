use std::path::PathBuf;
use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;
use stenust::app::effect::Effect;
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::{Model, RunningState};
use stenust::app::update::update;
use stenust::config::{Config, resolve_conjugation_table, resolve_dictionary_path};
use stenust::domain::conjugation::ConjugationError;
use stenust::domain::dictionary::Dictionary;
use stenust::ui::view::view;

fn main() -> Result<()> {
    color_eyre::install()?;

    let arg = std::env::args().nth(1);
    if let Some(rejected) = arg.as_deref().filter(|value| value.starts_with('-')) {
        eprintln!("{}", unrecognized_argument_message(rejected));
        std::process::exit(1);
    }

    let config = Config::load()?;
    let Some(path) = resolve_dictionary_path(arg, &config) else {
        eprintln!("{}", missing_dictionary_message());
        std::process::exit(1);
    };

    let conjugation = match resolve_conjugation_table(&config) {
        Ok(table) => table,
        Err(error) => {
            eprintln!("{}", conjugation_config_error_message(&error));
            std::process::exit(1);
        }
    };

    let model = Model {
        dictionary: Dictionary::open(&path)?,
        conjugation,
        steno_form: config.search_steno_form(),
        ..Default::default()
    };

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, model);
    ratatui::restore();
    result
}

fn unrecognized_argument_message(arg: &str) -> String {
    format!(
        "stenust: argumento não reconhecido: {arg}\n\
         \n\
         \x20 uso:\n\
         \x20     stenust [caminho/dicionario.json]"
    )
}

fn missing_dictionary_message() -> String {
    let config_path = Config::path()
        .unwrap_or_else(|| PathBuf::from("config.toml"))
        .display()
        .to_string();

    format!(
        "stenust: nenhum dicionário definido.\n\
         \n\
         \x20 informe o caminho como argumento:\n\
         \x20     stenust /caminho/dicionario.json\n\
         \n\
         \x20 ou defina em {config_path}:\n\
         \x20     dictionary = \"/caminho/dicionario.json\""
    )
}

fn conjugation_config_error_message(error: &ConjugationError) -> String {
    let detail = match error {
        ConjugationError::DuplicateSlot(name) => {
            format!("a flexão \"{name}\" aparece mais de uma vez")
        }
        ConjugationError::MissingRoot(name) => {
            format!("a flexão \"{name}\" tem template vazio ou sem {{raiz}}")
        }
    };
    format!("stenust: configuração de conjugação inválida: {detail}")
}

fn run(terminal: &mut DefaultTerminal, mut model: Model) -> Result<()> {
    while model.running_state == RunningState::Running {
        terminal.draw(|frame| view(&model, frame))?;

        if let Some(message) = poll_message(&model)? {
            let (next, effect) = update(model, message);
            model = next;
            if let Some(effect) = effect {
                perform(&effect, &model)?;
            }
        }
    }
    Ok(())
}

fn perform(effect: &Effect, model: &Model) -> Result<()> {
    match effect {
        Effect::SaveDictionary => model.dictionary.save(),
    }
}

fn poll_message(model: &Model) -> Result<Option<Message>> {
    if event::poll(Duration::from_millis(50))?
        && let Event::Key(key) = event::read()?
    {
        return Ok(map_key(model, key));
    }
    Ok(None)
}
