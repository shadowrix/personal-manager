use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

use crate::error::{Error, Result};
use crate::models::{ChecklistItem, TaskStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrenceSpan {
    pub from: String,
    #[serde(default)]
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub started_at: String,
    #[serde(default)]
    pub ended_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyTaskRecord {
    pub task_id: String,
    pub title: String,
    pub icon: String,
    pub color: String,
    pub planned_duration: i64,
    pub status: String,
    pub position: i64,
    #[serde(default)]
    pub sessions: Vec<SessionRecord>,
    #[serde(default)]
    pub checklist: Vec<StoredCheck>,
    #[serde(default)]
    pub today_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredCheck {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct ParsedTask {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub color: String,
    pub duration_secs: i64,
    pub daily: bool,
    pub date: Option<String>,
    pub position: i64,
    pub archived: bool,
    pub created_at: String,
    pub recurrence: Vec<RecurrenceSpan>,
    pub description: String,
    pub checklist: Vec<ChecklistItem>,
    pub extra: Mapping,
    pub trailing: String,
}

#[derive(Debug, Clone)]
pub struct ParsedDaily {
    pub date: String,
    pub tasks: Vec<DailyTaskRecord>,
    pub notes: String,
    pub extra: Mapping,
    pub heading: String,
}

pub fn split_document(content: &str) -> Result<(String, String)> {
    let trimmed = content.trim_start_matches('\u{feff}');
    if !trimmed.starts_with("---") {
        return Ok((String::new(), trimmed.to_string()));
    }
    let rest = &trimmed[3..];
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let Some(end) = rest.find("\n---") else {
        return Err(Error::validation("frontmatter is not closed"));
    };
    let yaml = rest[..end].to_string();
    let mut body = &rest[end + 4..];
    if let Some(stripped) = body.strip_prefix('\n') {
        body = stripped;
    }
    Ok((yaml, body.to_string()))
}

pub fn parse_task(content: &str, path: &str) -> Result<ParsedTask> {
    let (yaml, body) = split_document(content).map_err(|err| Error::InvalidMarkdown {
        path: path.to_string(),
        message: err.to_string(),
    })?;
    if yaml.trim().is_empty() {
        return Err(Error::InvalidMarkdown {
            path: path.to_string(),
            message: "missing frontmatter".into(),
        });
    }
    let mut map: Mapping =
        serde_yaml_ng::from_str(&yaml).map_err(|err| Error::InvalidMarkdown {
            path: path.to_string(),
            message: err.to_string(),
        })?;
    let id = take_string(&mut map, "id").ok_or_else(|| Error::InvalidMarkdown {
        path: path.to_string(),
        message: "id is required".into(),
    })?;
    let title = take_string(&mut map, "title").unwrap_or_else(|| "Untitled".into());
    let icon = take_string(&mut map, "icon").unwrap_or_else(|| "circle-check".into());
    let color = take_string(&mut map, "color").unwrap_or_else(|| "#8B9CF7".into());
    let duration_secs = take_i64(&mut map, "duration").unwrap_or(3600);
    let daily = take_bool(&mut map, "daily").unwrap_or(true);
    let date = take_string(&mut map, "date");
    let position = take_i64(&mut map, "position").unwrap_or(0);
    let archived = take_bool(&mut map, "archived").unwrap_or(false);
    let created_at =
        take_string(&mut map, "created_at").unwrap_or_else(|| "1970-01-01T00:00:00Z".into());
    let recurrence = take_recurrence(&mut map);
    let _ = markdown_plain_text(&body);
    let (description, checklist, trailing) = parse_task_body(&body);
    Ok(ParsedTask {
        id,
        title,
        icon,
        color,
        duration_secs,
        daily,
        date,
        position,
        archived,
        created_at,
        recurrence,
        description,
        checklist,
        extra: map,
        trailing,
    })
}

pub fn render_task(task: &ParsedTask) -> Result<String> {
    let mut map = task.extra.clone();
    map.insert(Value::from("id"), Value::from(task.id.clone()));
    map.insert(Value::from("title"), Value::from(task.title.clone()));
    map.insert(Value::from("icon"), Value::from(task.icon.clone()));
    map.insert(Value::from("color"), Value::from(task.color.clone()));
    map.insert(Value::from("duration"), Value::from(task.duration_secs));
    map.insert(Value::from("daily"), Value::from(task.daily));
    map.insert(
        Value::from("date"),
        match &task.date {
            Some(date) => Value::from(date.clone()),
            None => Value::Null,
        },
    );
    map.insert(Value::from("position"), Value::from(task.position));
    map.insert(Value::from("archived"), Value::from(task.archived));
    map.insert(
        Value::from("created_at"),
        Value::from(task.created_at.clone()),
    );
    map.insert(
        Value::from("recurrence"),
        serde_yaml_ng::to_value(&task.recurrence)?,
    );
    let yaml = serde_yaml_ng::to_string(&Value::Mapping(map))?;
    let mut body = String::new();
    body.push_str("## Description\n\n");
    body.push_str(task.description.trim());
    body.push_str("\n\n## Checklist\n\n");
    if task.checklist.is_empty() {
        body.push('\n');
    } else {
        for item in &task.checklist {
            body.push_str(if item.done { "- [x] " } else { "- [ ] " });
            body.push_str(&item.text);
            body.push('\n');
        }
    }
    if !task.trailing.trim().is_empty() {
        body.push('\n');
        body.push_str(task.trailing.trim());
        body.push('\n');
    }
    Ok(format!("---\n{yaml}---\n\n{body}"))
}

pub fn parse_daily(content: &str, path: &str) -> Result<ParsedDaily> {
    let (yaml, body) = split_document(content).map_err(|err| Error::InvalidMarkdown {
        path: path.to_string(),
        message: err.to_string(),
    })?;
    let mut map: Mapping =
        serde_yaml_ng::from_str(&yaml).map_err(|err| Error::InvalidMarkdown {
            path: path.to_string(),
            message: err.to_string(),
        })?;
    let date = take_string(&mut map, "date").ok_or_else(|| Error::InvalidMarkdown {
        path: path.to_string(),
        message: "date is required".into(),
    })?;
    let tasks_value = map
        .remove(Value::from("tasks"))
        .unwrap_or(Value::Sequence(vec![]));
    let tasks: Vec<DailyTaskRecord> =
        serde_yaml_ng::from_value(tasks_value).map_err(|err| Error::InvalidMarkdown {
            path: path.to_string(),
            message: err.to_string(),
        })?;
    let heading = body
        .lines()
        .find(|line| line.starts_with("# "))
        .unwrap_or("")
        .trim_start_matches("# ")
        .to_string();
    let notes = extract_daily_notes(&body);
    Ok(ParsedDaily {
        date,
        tasks,
        notes,
        extra: map,
        heading,
    })
}

pub fn render_daily(daily: &ParsedDaily) -> Result<String> {
    let mut map = daily.extra.clone();
    map.insert(Value::from("date"), Value::from(daily.date.clone()));
    map.insert(Value::from("tasks"), serde_yaml_ng::to_value(&daily.tasks)?);
    let yaml = serde_yaml_ng::to_string(&Value::Mapping(map))?;
    let heading = if daily.heading.trim().is_empty() {
        crate::timeutil::weekday_name(&daily.date).unwrap_or_else(|_| daily.date.clone())
    } else {
        daily.heading.clone()
    };
    Ok(format!(
        "---\n{yaml}---\n\n# {heading}\n\n## Daily notes\n\n{}\n",
        daily.notes.trim()
    ))
}

pub fn atomic_write(path: &Path, contents: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("md.tmp");
    {
        let mut file = File::create(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn status_of(record: &DailyTaskRecord) -> TaskStatus {
    TaskStatus::parse(&record.status).unwrap_or(TaskStatus::Pending)
}

fn markdown_plain_text(body: &str) -> String {
    let parser = Parser::new(body);
    let mut text = String::new();
    for event in parser {
        match event {
            Event::Text(value) | Event::Code(value) => {
                text.push_str(&value);
                text.push(' ');
            }
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph) => text.push('\n'),
            Event::Start(Tag::Item) => text.push_str("- "),
            _ => {}
        }
    }
    text
}

fn parse_task_body(body: &str) -> (String, Vec<ChecklistItem>, String) {
    let mut description = String::new();
    let mut checklist = Vec::new();
    let mut trailing = String::new();
    let mut section = "none";
    for line in body.lines() {
        if line.eq_ignore_ascii_case("## description") {
            section = "description";
            continue;
        }
        if line.eq_ignore_ascii_case("## checklist") {
            section = "checklist";
            continue;
        }
        if line.starts_with("## ") && section != "none" {
            section = "trailing";
            trailing.push_str(line);
            trailing.push('\n');
            continue;
        }
        match section {
            "description" => {
                description.push_str(line);
                description.push('\n');
            }
            "checklist" => {
                if let Some(item) = parse_check_line(line) {
                    checklist.push(item);
                }
            }
            "trailing" => {
                trailing.push_str(line);
                trailing.push('\n');
            }
            _ => {}
        }
    }
    (
        description.trim().to_string(),
        checklist,
        trailing.trim().to_string(),
    )
}

fn parse_check_line(line: &str) -> Option<ChecklistItem> {
    let line = line.trim();
    if let Some(text) = line
        .strip_prefix("- [x] ")
        .or_else(|| line.strip_prefix("- [X] "))
    {
        return Some(ChecklistItem {
            text: text.to_string(),
            done: true,
        });
    }
    line.strip_prefix("- [ ] ").map(|text| ChecklistItem {
        text: text.to_string(),
        done: false,
    })
}

fn extract_daily_notes(body: &str) -> String {
    let mut capture = false;
    let mut notes = String::new();
    for line in body.lines() {
        if line.eq_ignore_ascii_case("## daily notes") {
            capture = true;
            continue;
        }
        if capture && line.starts_with("## ") {
            break;
        }
        if capture {
            notes.push_str(line);
            notes.push('\n');
        }
    }
    notes.trim().to_string()
}

fn take_string(map: &mut Mapping, key: &str) -> Option<String> {
    let value = map.remove(Value::from(key))?;
    match value {
        Value::Null => None,
        Value::String(text) => Some(text),
        other => Some(other.as_str().unwrap_or("").to_string()).filter(|text| !text.is_empty()),
    }
}

fn take_i64(map: &mut Mapping, key: &str) -> Option<i64> {
    let value = map.remove(Value::from(key))?;
    value.as_i64().or_else(|| value.as_u64().map(|n| n as i64))
}

fn take_bool(map: &mut Mapping, key: &str) -> Option<bool> {
    let value = map.remove(Value::from(key))?;
    value.as_bool()
}

fn take_recurrence(map: &mut Mapping) -> Vec<RecurrenceSpan> {
    let Some(value) = map.remove(Value::from("recurrence")) else {
        return Vec::new();
    };
    serde_yaml_ng::from_value(value).unwrap_or_default()
}
