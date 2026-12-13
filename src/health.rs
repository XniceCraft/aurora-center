use crate::types::status::Status;

pub const WEIGHTS: [f32; 6] = [25.0, 25.0, 20.0, 15.0, 10.0, 5.0];

fn factor(status: Status) -> f32 {
    match status {
        Status::Safe => 1.0,
        Status::Attention => 0.8,
        Status::Problem => 0.4,
        Status::Unavailable => 0.5,
    }
}

pub fn score(statuses: [Status; 6]) -> f32 {
    statuses
        .into_iter()
        .zip(WEIGHTS)
        .map(|(status, weight)| weight * factor(status))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::score;
    use crate::types::status::Status;

    #[test]
    fn all_safe_is_full_score() {
        assert!((score([Status::Safe; 6]) - 100.0).abs() < f32::EPSILON);
    }

    #[test]
    fn attention_reduces_weighted_score() {
        assert!((score([Status::Attention; 6]) - 80.0).abs() < f32::EPSILON);
    }

    #[test]
    fn problem_has_lowest_score() {
        assert!((score([Status::Problem; 6]) - 40.0).abs() < f32::EPSILON);
    }

    #[test]
    fn unavailable_is_neutral() {
        assert!((score([Status::Unavailable; 6]) - 50.0).abs() < f32::EPSILON);
    }
}
