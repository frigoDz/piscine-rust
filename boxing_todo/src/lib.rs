pub mod err;

pub use err::{ParseErr, ReadErr};
use std::error::Error;
use std::fs;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let content = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => return Err(Box::new(ReadErr { child_err: Box::new(e) })),
        };
        let parsed = match json::parse(&content) {
            Ok(value) => value,
            Err(e) => return Err(Box::new(ParseErr::Malformed(Box::new(e)))),
        };
        let title = match parsed["title"].as_str() {
            Some(t) => t.to_string(),
            None => return Err(Box::new(ParseErr::Malformed("missing title".into()))),
        };
        let mut tasks = Vec::new();
        for item in parsed["tasks"].members() {
            let id = item["id"].as_u32();
            let description = item["description"].as_str();
            let level = item["level"].as_u32();

            match (id, description, level) {
                (Some(id), Some(description), Some(level)) => tasks.push(Task {
                    id,
                    description: description.to_string(),
                    level,
                }),
                _ => return Err(Box::new(ParseErr::Malformed("bad task".into()))),
            }
        }
        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }

        Ok(TodoList { title, tasks })
    }
}
