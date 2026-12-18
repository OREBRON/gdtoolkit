use crate::analysis::Function;

/// The highest complexity a function may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub cognitive: u32,
    pub cyclomatic: u32,
}

impl Limits {
    pub fn exceeded_by(&self, function: &Function) -> bool {
        function.cognitive > self.cognitive || function.cyclomatic > self.cyclomatic
    }
}
