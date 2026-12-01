use anyhow::Result;
use std::fs;
use std::path::Path;
use toml::Value;

use crate::fsutil::{path_exists, read_text};
use crate::packs::{load_pack, Pack, PackKind};
use crate::toml_text::toml_value;

fn frontmatter(text: &str) -> Option<(String, String)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let body = &rest[..end];
    let mut name = String::new();
    let mut description = String::new();
    for line in body.lines() {
        if let Some(value) = line.strip_prefix("name:") {
            name = value.trim().to_string();
        }
        if let Some(value) = line.strip_prefix("description:") {
            description = value.trim().to_string();
        }
    }
    Some((name, description))
}

fn validate_pack(pack: &Pack, problems: &mut Vec<String>) -> Result<()> {
    if pack.description.trim().is_empty() {
        problems.push(format!("{}: empty description", pack.id));
    }
    for (name, task) in &pack.tasks {
        let task = match task {
            Value::Table(task) => task,
            _ => {
                problems.push(format!("{}: task \"{name}\" has no description", pack.id));
                continue;
            }
        };
        let has_description = task
            .get("description")
            .and_then(Value::as_str)
            .map(|text| !text.trim().is_empty())
            .unwrap_or(false);
        if !has_description {
            problems.push(format!("{}: task \"{name}\" has no description", pack.id));
        }
        if !task.contains_key("run") && !task.contains_key("depends") {
            problems.push(format!(
                "{}: task \"{name}\" has no run or depends",
                pack.id
            ));
        }
    }
    for (key, value) in &pack.tools {
        if toml_value(value).is_err() {
            problems.push(format!("{}: invalid tool value \"{key}\"", pack.id));
        }
    }
    for skill in &pack.skills {
        let Some(text) = read_text(&skill.join("SKILL.md"))? else {
            continue;
        };
        let Some((name, description)) = frontmatter(&text) else {
            problems.push(format!(
                "{}: no name and description in frontmatter",
                skill.display()
            ));
            continue;
        };
        if description.is_empty() {
            problems.push(format!(
                "{}: no name and description in frontmatter",
                skill.display()
            ));
        }
        let folder = skill
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        if name != folder {
            problems.push(format!(
                "{}: name \"{name}\" does not match the directory",
                skill.display()
            ));
        }
    }
    if pack.kind != PackKind::Core && pack.agents.is_empty() {
        problems.push(format!("{}: no AGENTS.md", pack.id));
    }
    Ok(())
}

pub fn validate_all(repo: &Path) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    let mut count = 0;
    let core = load_pack(repo, PackKind::Core, "core")?;
    validate_pack(&core, &mut problems)?;
    count += 1;
    let groups = [
        (PackKind::Language, "languages"),
        (PackKind::Direction, "directions"),
        (PackKind::Practice, "practices"),
    ];
    for (kind, folder) in groups {
        let dir = repo.join(folder);
        if !path_exists(&dir) {
            continue;
        }
        let mut names: Vec<String> = fs::read_dir(&dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        for name in names {
            if !path_exists(&dir.join(&name).join("pack.toml")) {
                continue;
            }
            let pack = load_pack(repo, kind, &name)?;
            validate_pack(&pack, &mut problems)?;
            count += 1;
        }
    }
    println!("harness: packs checked — {count}");
    Ok(problems)
}
