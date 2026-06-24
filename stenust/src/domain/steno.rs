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
