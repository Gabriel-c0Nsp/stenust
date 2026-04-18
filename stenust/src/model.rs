#[derive(Debug, Default)]
pub struct Model {
    pub running_state: RunningState
}

impl Model {
    pub fn new(self) -> Model {
        let mut model = self;
        
        model
    }
}
#[derive(Debug, Default, PartialOrd, PartialEq, Eq)]
pub enum RunningState {
    #[default]
    Running,
    Done
}
