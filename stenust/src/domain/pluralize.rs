fn strip(word: &str, suffix_chars: usize) -> String {
    let keep = word.chars().count().saturating_sub(suffix_chars);
    word.chars().take(keep).collect()
}

pub fn pluralize_word(word: &str) -> Vec<String> {
    let lower = word.to_lowercase();

    if lower.ends_with("ção") || lower.ends_with("são") || lower.ends_with("zão") {
        return vec![format!("{}ões", strip(word, 2))];
    }
    if lower.ends_with("ão") {
        let stem = strip(word, 2);
        return vec![
            format!("{stem}ões"),
            format!("{stem}ãos"),
            format!("{stem}ães"),
        ];
    }
    if lower.ends_with("al") {
        return vec![format!("{}ais", strip(word, 2))];
    }
    if lower.ends_with("el") {
        return vec![format!("{}éis", strip(word, 2))];
    }
    if lower.ends_with("ol") {
        return vec![format!("{}óis", strip(word, 2))];
    }
    if lower.ends_with("ul") {
        return vec![format!("{}uis", strip(word, 2))];
    }
    if lower.ends_with('m') {
        return vec![format!("{}ns", strip(word, 1))];
    }
    if lower.ends_with('r') || lower.ends_with('z') {
        return vec![format!("{word}es")];
    }
    if lower.ends_with('s') {
        return vec![word.to_string(), format!("{word}es")];
    }
    if lower.ends_with('x') {
        return vec![word.to_string()];
    }
    vec![format!("{word}s")]
}

pub fn pluralize_steno(steno: &str) -> Vec<String> {
    if steno.ends_with("SZ") {
        return vec![steno.to_string()];
    }
    if steno.ends_with('Z') {
        return vec![format!("{}SZ", strip(steno, 1))];
    }
    if steno.ends_with('D') || steno.ends_with('S') {
        return vec![format!("{steno}Z")];
    }
    vec![format!("{steno}S")]
}
