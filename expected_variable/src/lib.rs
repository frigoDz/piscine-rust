use convert_case::{Case, Casing};
use edit_distance::edit_distance;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    let compared = compared.to_lowercase();
    let expected = expected.to_lowercase();

    if !compared.is_case(Case::Snake) && !compared.is_case(Case::Camel) {
        return None;
    }

    let distance = edit_distance(&compared, &expected);
    let length = expected.chars().count();
    let percent = (length.saturating_sub(distance) * 100) as f64 / length as f64;

    if percent > 50.0 {
        Some(format!("{}%", percent.round()))
    } else {
        None
    }
}
