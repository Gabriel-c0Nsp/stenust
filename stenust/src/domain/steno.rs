use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steno {
    raw: String,
}

impl Steno {
    pub fn new(raw: impl Into<String>) -> Self {
        Self { raw: raw.into() }
    }

    pub fn canonical(&self) -> &str {
        &self.raw
    }

    pub fn reduced(&self) -> String {
        reduce(&self.raw)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StenoForm {
    #[default]
    Canonical,
    Reduced,
}

impl StenoForm {
    pub fn toggled(self) -> Self {
        match self {
            Self::Canonical => Self::Reduced,
            Self::Reduced => Self::Canonical,
        }
    }

    pub fn display(self, steno: &str) -> Cow<'_, str> {
        match self {
            Self::Canonical => Cow::Borrowed(steno),
            Self::Reduced => Cow::Owned(reduce(steno)),
        }
    }
}

pub fn strip_whitespace(stroke: &str) -> String {
    stroke.chars().filter(|c| !c.is_whitespace()).collect()
}

const LEFT: [char; 7] = ['S', 'K', 'T', 'F', 'P', 'L', 'R'];
const RIGHT: [char; 10] = ['R', 'W', 'B', 'P', 'G', 'H', 'T', 'S', 'D', 'Z'];
const LAYOUT_CHARS: &str = "SKTFPLRAO*EUWBGHDZ-";

const LEFT_CHORDS: [(&str, char); 9] = [
    ("FPLR", 'J'),
    ("KTFP", 'G'),
    ("SLR", 'X'),
    ("KT", 'D'),
    ("TP", 'B'),
    ("FP", 'M'),
    ("LR", 'N'),
    ("TF", 'V'),
    ("SK", 'C'),
];
const RIGHT_CHORDS: [(&str, char); 7] = [
    ("RWBP", 'X'),
    ("BPGH", 'J'),
    ("BP", 'N'),
    ("BG", 'M'),
    ("GH", 'L'),
    ("PH", 'K'),
    ("W", 'F'),
];

#[derive(Default)]
struct Stroke {
    left: Vec<char>,
    a: bool,
    o: bool,
    star: bool,
    e: bool,
    u: bool,
    right: Vec<char>,
}

impl Stroke {
    fn set_mid(&mut self, c: char) {
        match c {
            'A' => self.a = true,
            'O' => self.o = true,
            '*' => self.star = true,
            'E' => self.e = true,
            'U' => self.u = true,
            _ => {}
        }
    }

    fn render(&self) -> String {
        let left: String = self.left.iter().collect();
        let right: String = self.right.iter().collect();
        join_banks(&left, &self.vowels(), &right)
    }

    fn vowels(&self) -> String {
        [
            (self.a, 'A'),
            (self.o, 'O'),
            (self.star, '*'),
            (self.e, 'E'),
            (self.u, 'U'),
        ]
        .iter()
        .filter(|(pressed, _)| *pressed)
        .map(|(_, key)| key)
        .collect()
    }

    fn reduced_vowels(&self) -> String {
        if self.star {
            return self.vowels().replace("EU", "I");
        }
        match (self.a, self.o, self.e, self.u) {
            (true, true, true, true) => "UI".to_string(),
            (true, true, true, false) => "EI".to_string(),
            (true, false, true, true) => "AI".to_string(),
            (false, true, true, true) => "OI".to_string(),
            (false, false, true, true) => "I".to_string(),
            _ => self.vowels(),
        }
    }

    fn has_valid_banks(&self) -> bool {
        is_valid_bank(&self.left, &LEFT) && is_valid_bank(&self.right, &RIGHT)
    }
}

fn join_banks(left: &str, vowels: &str, right: &str) -> String {
    let boundary = if vowels.is_empty() && !right.is_empty() {
        "-"
    } else {
        ""
    };
    format!("{left}{vowels}{boundary}{right}")
}

fn is_valid_bank(keys: &[char], bank: &[char]) -> bool {
    keys.iter()
        .enumerate()
        .all(|(i, key)| bank.contains(key) && !keys[..i].contains(key))
}

fn reduce_bank(keys: &[char], bank: &[char], chords: &[(&str, char)]) -> String {
    let mut free = keys.to_vec();
    let mut placed = Vec::new();
    for (chord, letter) in chords {
        if chord.chars().all(|key| free.contains(&key)) {
            free.retain(|key| !chord.contains(*key));
            let position = chord.chars().map(|key| order_index(bank, key)).min();
            placed.push((position.unwrap_or(usize::MAX), *letter));
        }
    }
    placed.extend(free.iter().map(|key| (order_index(bank, *key), *key)));
    placed.sort_by_key(|(index, _)| *index);
    placed.into_iter().map(|(_, key)| key).collect()
}

fn reduce_stroke(stroke: &str) -> String {
    if !stroke.chars().all(|c| LAYOUT_CHARS.contains(c)) {
        return stroke.to_string();
    }
    let parsed = parse_stroke(stroke);
    if !parsed.has_valid_banks() || parsed.render() != stroke {
        return stroke.to_string();
    }
    join_banks(
        &reduce_bank(&parsed.left, &LEFT, &LEFT_CHORDS),
        &parsed.reduced_vowels(),
        &reduce_bank(&parsed.right, &RIGHT, &RIGHT_CHORDS),
    )
}

pub fn reduce(steno: &str) -> String {
    steno
        .split('/')
        .map(reduce_stroke)
        .collect::<Vec<_>>()
        .join("/")
}

fn is_mid(c: char) -> bool {
    matches!(c, 'A' | 'O' | '*' | 'E' | 'U')
}

fn order_index(bank: &[char], c: char) -> usize {
    bank.iter().position(|x| *x == c).unwrap_or(usize::MAX)
}

fn parse_stroke(stroke: &str) -> Stroke {
    let stroke: String = stroke.chars().filter(|c| !c.is_whitespace()).collect();
    let stroke = stroke.as_str();
    let mut s = Stroke::default();
    if let Some(idx) = stroke.find('-') {
        for c in stroke[..idx].chars() {
            if is_mid(c) {
                s.set_mid(c);
            } else {
                s.left.push(c);
            }
        }
        for c in stroke[idx + 1..].chars() {
            if is_mid(c) {
                s.set_mid(c);
            } else {
                s.right.push(c);
            }
        }
    } else {
        let mut seen_mid = false;
        for c in stroke.chars() {
            if is_mid(c) {
                s.set_mid(c);
                seen_mid = true;
            } else if seen_mid {
                s.right.push(c);
            } else {
                s.left.push(c);
            }
        }
    }
    s.left.sort_by_key(|c| order_index(&LEFT, *c));
    s.right.sort_by_key(|c| order_index(&RIGHT, *c));
    s
}

pub fn canonicalize_stroke(stroke: &str) -> String {
    parse_stroke(stroke).render()
}

pub fn add_asterisk(stroke: &str) -> String {
    let mut s = parse_stroke(stroke);
    s.star = true;
    s.render()
}

pub fn add_final_s(stroke: &str) -> String {
    let mut s = parse_stroke(stroke);
    if !s.right.contains(&'S') {
        s.right.push('S');
        s.right.sort_by_key(|c| order_index(&RIGHT, *c));
    }
    s.render()
}
