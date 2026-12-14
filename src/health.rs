use crate::types::status::Status;

pub const WEIGHTS: [f32; 5] = [30.0, 25.0, 20.0, 15.0, 10.0];

fn factor(status: Status) -> f32 {
    match status {
        Status::Safe => 1.0,
        Status::Attention => 0.8,
        Status::Problem => 0.4,
        Status::Unavailable => 0.5,
    }
}

pub fn score(statuses: [Status; 5]) -> f32 {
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
        assert!((score([Status::Safe; 5]) - 100.0).abs() < f32::EPSILON);
    }

    #[test]
    fn attention_reduces_weighted_score() {
        assert!((score([Status::Attention; 5]) - 80.0).abs() < f32::EPSILON);
    }

    #[test]
    fn problem_has_lowest_score() {
        assert!((score([Status::Problem; 5]) - 40.0).abs() < f32::EPSILON);
    }

    #[test]
    fn unavailable_is_neutral() {
        assert!((score([Status::Unavailable; 5]) - 50.0).abs() < f32::EPSILON);
    }
}
