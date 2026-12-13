#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Safe,
    Attention,
    Problem,
    Unavailable,
}

impl Status {
    pub fn is_healthy(self) -> bool {
        self == Self::Safe
    }
}
