use commits_stats::{commits_per_week, commits_per_author};

fn main() {
	let contents = include_str!("commits.json");
	let serialized = json::parse(contents).unwrap_or_else(|_| json::JsonValue::new_array());
	println!("{:?}", commits_per_week(&serialized));
	println!("{:?}", commits_per_author(&serialized));
}

