use json::{object, JsonValue};

pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

pub fn calculate_macros(foods: &[Food]) -> JsonValue {
    let mut cals = 0.0;
    let mut carbs = 0.0;
    let mut proteins = 0.0;
    let mut fats = 0.0;

    for food in foods {
        let kcal: f64 = food.calories.1.trim_end_matches("kcal").parse().unwrap();
        cals += kcal * food.nbr_of_portions;
        carbs += food.carbs * food.nbr_of_portions;
        proteins += food.proteins * food.nbr_of_portions;
        fats += food.fats * food.nbr_of_portions;
    }

    object! {
        cals: round2(cals),
        carbs: round2(carbs),
        proteins: round2(proteins),
        fats: round2(fats),
    }
}
