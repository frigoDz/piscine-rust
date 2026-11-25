use chrono::{Datelike, NaiveDate, Weekday};

pub fn middle_day(year: u32) -> Option<Weekday> {
    let middle = NaiveDate::from_yo_opt(year as i32, 183)?;

    if middle.leap_year() {
        None    
    } else {
        Some(middle.weekday())
    }
}
