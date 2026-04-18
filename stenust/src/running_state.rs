#[derive(Debug, Default, PartialOrd, PartialEq, Eq)]
pub enum RunningState {
    #[default]
    Running,
    Done
}