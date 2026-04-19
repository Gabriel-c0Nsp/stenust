pub enum Message {
    HandleInput(char),
}

#[derive(Debug, Default, Clone)]
pub struct Model {
    pub running_state: RunningState,
    pub input: char,
}
#[derive(Debug, Default, PartialOrd, PartialEq, Eq, Clone)]
pub enum RunningState {
    #[default]
    Running,
    Done,
}
