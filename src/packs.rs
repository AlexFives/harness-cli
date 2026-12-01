use anyhow::{anyhow, bail, Result};
use std::fs;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

use crate::fsutil::{join, path_exists, read_text};
use crate::toml_text::{as_map, parse_toml};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PackKind {
    Core,
    Language,
    Direction,
    Practice,
}

impl PackKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PackKind::Core => "core",
            PackKind::Language => "language",
            PackKind::Direction => "direction",
            PackKind::Practice => "practice",
        }
    }

    fn folder(self) -> &'static str {
        match self {
            PackKind::Core => "",
            PackKind::Language => "languages",
            PackKind::Direction => "directions",
            PackKind::Practice => "practices",
        }
    }
}

#[derive(Clone)]
pub struct Pack {
    pub id: String,
    pub kind: PackKind,
    pub description: String,
    pub root: PathBuf,
    pub agents: Vec<String>,
    pub tools: Table,
    pub tasks: Table,
    pub checks: Vec<String>,
    pub skills: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
}

#[derive(Clone)]
pub struct Target {
    pub dir: String,
    pub direction: String,
    pub language: String,
}

pub struct Manifest {
    pub packs: Vec<String>,
    pub targets: Vec<Target>,
}

fn string_array(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn load_manifest(project: &Path) -> Result<Manifest> {
    let path = project.join("harness.toml");
    let Some(text) = read_text(&path)? else {
        bail!(
            "No {}. Create harness.toml or take a profile from profiles/.",
            path.display()
        );
    };
    let label = path.display().to_string();
    let data = parse_toml(&text, &label)?;
    let packs = string_array(data.get("packs"));
    let raw_targets = match data.get("targets") {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    let mut targets = Vec::new();
    for (index, raw) in raw_targets.iter().enumerate() {
        let target = as_map(Some(raw));
        let dir = target.get("dir").and_then(Value::as_str);
        let direction = target.get("direction").and_then(Value::as_str);
        let language = target.get("language").and_then(Value::as_str);
        let (Some(dir), Some(direction), Some(language)) = (dir, direction, language) else {
            bail!("targets[{index}] in {label}: dir, direction, and language are required");
        };
        if dir.trim().is_empty() {
            bail!("targets[{index}] in {label}: dir cannot be empty");
        }
        targets.push(Target {
            dir: dir.to_string(),
            direction: direction.to_string(),
            language: language.to_string(),
        });
    }
    if targets.is_empty() {
        bail!("{label}: at least one [[targets]] is required");
    }
    let mut dirs: Vec<&str> = Vec::new();
    for target in &targets {
        if dirs.contains(&target.dir.as_str()) {
            bail!("{label}: directory \"{}\" is listed twice", target.dir);
        }
        dirs.push(&target.dir);
    }
    Ok(Manifest { packs, targets })
}

pub fn load_pack(repo: &Path, kind: PackKind, id: &str) -> Result<Pack> {
    let root = if kind == PackKind::Core {
        repo.join("core")
    } else {
        repo.join(kind.folder()).join(id)
    };
    let manifest_path = root.join("pack.toml");
    let Some(manifest_text) = read_text(&manifest_path)? else {
        bail!("No {}", manifest_path.display());
    };
    let manifest = parse_toml(&manifest_text, &manifest_path.display().to_string())?;
    let meta = as_map(manifest.get("pack"));
    let meta_id = meta.get("id").and_then(Value::as_str).unwrap_or("");
    if meta_id != id {
        bail!(
            "{}: id \"{meta_id}\" does not match \"{id}\"",
            manifest_path.display()
        );
    }
    let meta_kind = meta.get("kind").and_then(Value::as_str).unwrap_or("");
    if meta_kind != kind.as_str() {
        bail!(
            "{}: kind \"{meta_kind}\" does not match \"{}\"",
            manifest_path.display(),
            kind.as_str()
        );
    }

    let mut agents = Vec::new();
    if let Some(text) = read_text(&root.join("AGENTS.md"))? {
        agents.push(text.trim().to_string());
    }
    let rules_dir = root.join("rules");
    if path_exists(&rules_dir) {
        let mut names: Vec<String> = fs::read_dir(&rules_dir)?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        for name in names {
            if !name.ends_with(".md") {
                continue;
            }
            if let Some(text) = read_text(&rules_dir.join(&name))? {
                agents.push(text.trim().to_string());
            }
        }
    }

    let tools = match read_text(&root.join("mise.fragment.toml"))? {
        Some(text) => {
            let data = parse_toml(
                &text,
                &root.join("mise.fragment.toml").display().to_string(),
            )?;
            as_map(data.get("tools"))
        }
        None => Table::new(),
    };
    let tasks = match read_text(&root.join("tasks.fragment.toml"))? {
        Some(text) => {
            let data = parse_toml(
                &text,
                &root.join("tasks.fragment.toml").display().to_string(),
            )?;
            as_map(data.get("tasks"))
        }
        None => Table::new(),
    };

    let checks = string_array(as_map(manifest.get("checks")).get("tasks"));

    let skills_dir = root.join("skills");
    let mut skills = Vec::new();
    if path_exists(&skills_dir) {
        for entry in fs::read_dir(&skills_dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let skill = entry.path();
            if path_exists(&skill.join("SKILL.md")) {
                skills.push(skill);
            }
        }
    }

    let files = string_array(as_map(manifest.get("install")).get("files"))
        .iter()
        .map(|item| join(&root, item))
        .collect();

    Ok(Pack {
        id: id.to_string(),
        kind,
        description: meta
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        root,
        agents,
        tools,
        tasks,
        checks,
        skills,
        files,
    })
}

pub fn missing_repo_error() -> anyhow::Error {
    anyhow!("No harness repository found. Pass --repo <path> or set HARNESS_REPO.")
}
