use std::collections::HashMap;
use chrono::{DateTime, Datelike};

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut result = HashMap::new();

    for commit in data.members() {
        let author = commit["author"]["login"].as_str().unwrap_or("unknown");
        *result.entry(author.to_string()).or_insert(0) += 1;
    }

    result
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut result = HashMap::new();

    for commit in data.members() {
        let Some(date) = commit["commit"]["author"]["date"].as_str() else {
            continue;
        };
        let Ok(date) = DateTime::parse_from_rfc3339(date) else {
            continue;
        };
        let week = date.iso_week();
        let week = format!("{}-W{}", week.year(), week.week());

        *result.entry(week).or_insert(0) += 1;
    }

    result
}
