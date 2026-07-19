use stenust::config::{Config, resolve_dictionary_path};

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
    };

    let resolved = resolve_dictionary_path(None, &config).expect("path");

    assert!(resolved.ends_with("main.json"));
}

#[test]
fn command_line_argument_wins_over_config() {
    let config = Config {
        dictionary: "/tmp/config.json".to_string(),
    };

    let resolved =
        resolve_dictionary_path(Some("/tmp/argumento.json".to_string()), &config).expect("path");

    assert!(resolved.ends_with("argumento.json"));
}

#[test]
fn blank_argument_falls_back_to_config() {
    let config = Config {
        dictionary: "/tmp/config.json".to_string(),
    };

    let resolved = resolve_dictionary_path(Some("   ".to_string()), &config).expect("path");

    assert!(resolved.ends_with("config.json"));
}

#[test]
fn expands_a_leading_tilde_in_the_configured_path() {
    let config = Config {
        dictionary: "~/plover/main.json".to_string(),
    };

    let resolved = resolve_dictionary_path(None, &config).expect("path");

    let home = dirs::home_dir().expect("home dir");
    assert!(
        resolved.starts_with(&home),
        "expected under {home:?}: {resolved:?}"
    );
    assert!(resolved.ends_with("plover/main.json"));
}
