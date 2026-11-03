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
        todo!("RF-04.1: derive the reduced steno form (EU -> I)")
    }
}

pub fn strip_whitespace(stroke: &str) -> String {
    stroke.chars().filter(|c| !c.is_whitespace()).collect()
}

const LEFT: [char; 7] = ['S', 'K', 'T', 'F', 'P', 'L', 'R'];
const RIGHT: [char; 10] = ['R', 'W', 'B', 'P', 'G', 'H', 'T', 'S', 'D', 'Z'];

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
        let mut out = String::new();
        out.extend(self.left.iter());
        if self.a {
            out.push('A');
        }
        if self.o {
            out.push('O');
        }
        if self.star {
            out.push('*');
        }
        if self.e {
            out.push('E');
        }
        if self.u {
            out.push('U');
        }
        let mid = self.a || self.o || self.star || self.e || self.u;
        if !self.right.is_empty() {
            if !mid {
                out.push('-');
            }
            out.extend(self.right.iter());
        }
        out
    }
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
