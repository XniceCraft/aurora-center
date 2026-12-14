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

    pub fn severity(self) -> u8 {
        match self {
            Self::Safe => 0,
            Self::Unavailable => 1,
            Self::Attention => 2,
            Self::Problem => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Safe => "Aman",
            Self::Attention => "Perlu perhatian",
            Self::Problem => "Bermasalah",
            Self::Unavailable => "Tidak tersedia",
        }
    }
}
