use crate::domain::steno::add_asterisk;

pub fn feminize_word(word: &str) -> Option<String> {
    let last = word.chars().last()?;
    match last.to_ascii_lowercase() {
        'a' => None,
        'o' => {
            let keep = word.chars().count().saturating_sub(1);
            let mut feminine: String = word.chars().take(keep).collect();
            feminine.push('a');
            Some(feminine)
        }
        _ => Some(format!("{word}a")),
    }
}

pub fn feminize_steno(steno: &str) -> String {
    add_asterisk(steno)
}
