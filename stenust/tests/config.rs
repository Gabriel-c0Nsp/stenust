use stenust::config::{Config, resolve_conjugation_table, resolve_dictionary_path};
use stenust::domain::conjugation::{ConjugationError, ConjugationTable};
use stenust::domain::steno::StenoForm;

#[test]
fn parses_a_configured_dictionary_path() {
    let config = Config::parse("dictionary = \"/tmp/main.json\"").expect("valid TOML should parse");

    assert_eq!(config.dictionary, "/tmp/main.json");
}

#[test]
fn defaults_to_an_empty_dictionary_when_the_key_is_absent() {
    let config = Config::parse("").expect("empty TOML is valid");

    assert_eq!(config, Config::default());
}

#[test]
fn rejects_malformed_toml() {
    let result = Config::parse("dictionary = ");

    assert!(
        result.is_err(),
        "malformed TOML must not silently become Default"
    );
}

#[test]
fn missing_config_file_becomes_default() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");

    let config = Config::load_from(&path).expect("a missing config file is not an error");

    assert_eq!(config, Config::default());
}

#[test]
fn loads_config_from_disk() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "dictionary = \"/tmp/main.json\"").expect("write");

    let config = Config::load_from(&path).expect("load");

    assert_eq!(config.dictionary, "/tmp/main.json");
}

#[test]
fn empty_configured_dictionary_resolves_to_none() {
    let config = Config::default();

    assert_eq!(resolve_dictionary_path(None, &config), None);
}

#[test]
fn resolves_the_configured_dictionary_when_there_is_no_argument() {
    let config = Config {
        dictionary: "/tmp/main.json".to_string(),
        ..Config::default()
    };

    let resolved = resolve_dictionary_path(None, &config).expect("path");

    assert!(resolved.ends_with("main.json"));
}

#[test]
fn command_line_argument_wins_over_config() {
    let config = Config {
        dictionary: "/tmp/config.json".to_string(),
        ..Config::default()
    };

    let resolved =
        resolve_dictionary_path(Some("/tmp/argumento.json".to_string()), &config).expect("path");

    assert!(resolved.ends_with("argumento.json"));
}

#[test]
fn blank_argument_falls_back_to_config() {
    let config = Config {
        dictionary: "/tmp/config.json".to_string(),
        ..Config::default()
    };

    let resolved = resolve_dictionary_path(Some("   ".to_string()), &config).expect("path");

    assert!(resolved.ends_with("config.json"));
}

#[test]
fn expands_a_leading_tilde_in_the_configured_path() {
    let config = Config {
        dictionary: "~/plover/main.json".to_string(),
        ..Config::default()
    };

    let resolved = resolve_dictionary_path(None, &config).expect("path");

    let home = dirs::home_dir().expect("home dir");
    assert!(
        resolved.starts_with(&home),
        "expected under {home:?}: {resolved:?}"
    );
    assert!(resolved.ends_with("plover/main.json"));
}

#[test]
fn absent_conjugacao_section_yields_the_default_table() {
    let config = Config::parse("dictionary = \"/tmp/d.json\"").unwrap();
    assert_eq!(
        resolve_conjugation_table(&config).unwrap(),
        ConjugationTable::default()
    );
}

#[test]
fn enabled_flexoes_are_kept_in_declared_order() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "presente_eu"
palavra = "{raiz}"
esteno = "{raiz}"

[[conjugacao.flexao]]
habilitado = false
nome = "presente_ele"
palavra = "{^raiz}a"
esteno = "*{raiz}"

[[conjugacao.flexao]]
nome = "preterito_eu"
palavra = "{^raiz}ei"
esteno = "{raiz}/*EU"
"#;
    let config = Config::parse(toml).unwrap();
    let table = resolve_conjugation_table(&config).unwrap();
    let names: Vec<&str> = table.slots.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["presente_eu", "preterito_eu"]);
}

#[test]
fn duplicate_name_is_rejected() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "x"
palavra = "{raiz}"
esteno = "{raiz}"

[[conjugacao.flexao]]
nome = "x"
palavra = "{^raiz}a"
esteno = "*{raiz}"
"#;
    let config = Config::parse(toml).unwrap();
    assert_eq!(
        resolve_conjugation_table(&config),
        Err(ConjugationError::DuplicateSlot("x".to_string()))
    );
}

#[test]
fn template_without_root_is_rejected() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "x"
palavra = "ei"
esteno = "{raiz}/*EU"
"#;
    let config = Config::parse(toml).unwrap();
    assert_eq!(
        resolve_conjugation_table(&config),
        Err(ConjugationError::MissingRoot("x".to_string()))
    );
}

#[test]
fn example_config_matches_the_default_table() {
    let toml = include_str!("../config.example.toml");
    let config = Config::parse(toml).unwrap();
    assert_eq!(
        resolve_conjugation_table(&config).unwrap(),
        ConjugationTable::default()
    );
}

#[test]
fn a_single_word_template_string_still_parses() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "preterito_eu"
palavra = "{^raiz}ei"
esteno = "{raiz}/*EU"
"#;
    let config = Config::parse(toml).unwrap();
    let table = resolve_conjugation_table(&config).unwrap();

    assert_eq!(table.slots[0].word_templates, vec!["{^raiz}ei"]);
}

#[test]
fn a_list_of_word_templates_parses_into_alternatives() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "gerundio"
palavra = ["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
esteno = "{raiz}/*D"
"#;
    let config = Config::parse(toml).unwrap();
    let table = resolve_conjugation_table(&config).unwrap();

    assert_eq!(
        table.slots[0].word_templates,
        vec!["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
    );
}

#[test]
fn an_empty_word_template_list_is_rejected() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "x"
palavra = []
esteno = "{raiz}/*D"
"#;
    let config = Config::parse(toml).unwrap();

    assert_eq!(
        resolve_conjugation_table(&config),
        Err(ConjugationError::MissingRoot("x".to_string()))
    );
}

#[test]
fn search_opens_canonical_when_the_reduced_form_key_is_absent() {
    let config = Config::parse("").unwrap();
    assert!(!config.busca_forma_reduzida);
    assert_eq!(config.search_steno_form(), StenoForm::Canonical);
}

#[test]
fn search_opens_reduced_when_configured() {
    let config = Config::parse("busca_forma_reduzida = true").unwrap();
    assert_eq!(config.search_steno_form(), StenoForm::Reduced);
}

#[test]
fn explicit_false_keeps_the_canonical_form() {
    let config = Config::parse("busca_forma_reduzida = false").unwrap();
    assert_eq!(config.search_steno_form(), StenoForm::Canonical);
}

#[test]
fn rejects_a_non_boolean_reduced_form_value() {
    assert!(Config::parse("busca_forma_reduzida = \"sim\"").is_err());
}
