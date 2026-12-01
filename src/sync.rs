use anyhow::{bail, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

use crate::fsutil::{
    copy_dir, dirs_equal, display_path, join, list_files, path_exists, read_text, write_text,
};
use crate::packs::{load_manifest, load_pack, Pack, PackKind, Target};
use crate::toml_text::{
    as_map, ensure_newline, insert_tools_region, parse_toml, replace_hash_region, serialize_tasks,
    serialize_tools, strip_hash_region, substitute_dir,
};

pub struct TextFile {
    pub path: PathBuf,
    pub content: String,
}

pub struct SkillCopy {
    pub name: String,
    pub source: PathBuf,
    pub destination: PathBuf,
}

pub struct TreeCopy {
    pub source: PathBuf,
    pub destination: PathBuf,
}

pub struct Plan {
    pub texts: Vec<TextFile>,
    pub skills: Vec<SkillCopy>,
    pub trees: Vec<TreeCopy>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChangeStatus {
    Created,
    Updated,
    Unchanged,
}

impl ChangeStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ChangeStatus::Created => "created",
            ChangeStatus::Updated => "updated",
            ChangeStatus::Unchanged => "unchanged",
        }
    }
}

pub struct Change {
    pub path: PathBuf,
    pub status: ChangeStatus,
}

pub struct SyncResult {
    pub changes: Vec<Change>,
    pub warnings: Vec<String>,
    pub changed: bool,
}

struct Block {
    id: String,
    body: String,
}

fn render_blocks(blocks: &[Block]) -> String {
    let parts: Vec<String> = blocks
        .iter()
        .map(|block| {
            format!(
                "<!-- pack: {} -->\n{}\n<!-- /pack: {} -->",
                block.id,
                block.body.trim(),
                block.id
            )
        })
        .collect();
    format!(
        "<!-- harness:begin blocks -->\n\n{}\n\n<!-- harness:end blocks -->",
        parts.join("\n\n")
    )
}

fn first_heading(text: &str) -> Option<(usize, usize)> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if bare.starts_with("# ") && bare.len() > 2 {
            return Some((offset, bare.len()));
        }
        offset += line.len();
    }
    None
}

fn compose_agents(existing: Option<&str>, title: &str, blocks: &[Block]) -> Result<String> {
    let region = render_blocks(blocks);
    let Some(existing) = existing else {
        return Ok(format!("# {title}\n\n{region}\n"));
    };
    if existing.trim().is_empty() {
        return Ok(format!("# {title}\n\n{region}\n"));
    }
    if let Some(start) = existing.find("<!-- harness:begin blocks -->") {
        let Some(end) = existing.find("<!-- harness:end blocks -->") else {
            bail!("AGENTS.md has no closing blocks marker");
        };
        let marker = "<!-- harness:end blocks -->";
        return Ok(format!(
            "{}{region}{}",
            &existing[..start],
            &existing[end + marker.len()..]
        ));
    }
    if let Some((index, length)) = first_heading(existing) {
        return Ok(format!(
            "{}\n\n{region}\n{}",
            &existing[..index + length],
            existing[index + length..].trim_start_matches('\n')
        ));
    }
    Ok(format!("{region}\n\n{existing}"))
}

fn pack_blocks(packs: &[Pack]) -> Vec<Block> {
    packs
        .iter()
        .filter(|pack| !pack.agents.is_empty())
        .map(|pack| Block {
            id: pack.id.clone(),
            body: pack.agents.join("\n\n"),
        })
        .collect()
}

fn merge_tools(packs: &[Pack], warnings: &mut Vec<String>) -> Table {
    let mut tools = Table::new();
    for pack in packs {
        for (key, value) in &pack.tools {
            if let Some(existing) = tools.get(key) {
                if existing != value {
                    warnings.push(format!(
                        "Tool \"{key}\" is set in several packs; \"{}\" wins",
                        pack.id
                    ));
                }
            }
            tools.insert(key.clone(), value.clone());
        }
    }
    tools
}

fn merge_target_tasks(
    packs: &[Pack],
    target: &Target,
    tasks: &mut Table,
    owners: &mut HashMap<String, String>,
) -> Result<()> {
    for pack in packs {
        for (name, value) in &pack.tasks {
            let task = substitute_dir(value, &target.dir);
            if let Some(previous) = owners.get(name) {
                bail!(
                    "Task \"{name}\" is declared in packs \"{previous}\" and \"{}\"",
                    pack.id
                );
            }
            owners.insert(name.clone(), pack.id.clone());
            tasks.insert(name.clone(), task);
        }
    }
    Ok(())
}

fn merge_practice_tasks(
    packs: &[Pack],
    tasks: &mut Table,
    owners: &mut HashMap<String, String>,
) -> Result<()> {
    for pack in packs {
        for (name, value) in &pack.tasks {
            if let Some(previous) = owners.get(name) {
                bail!(
                    "Task \"{name}\" is declared in packs \"{previous}\" and \"{}\"",
                    pack.id
                );
            }
            owners.insert(name.clone(), pack.id.clone());
            tasks.insert(name.clone(), value.clone());
        }
    }
    Ok(())
}

fn base_mise(text: &str) -> Result<Table> {
    let stripped = strip_hash_region(&strip_hash_region(text, "tools")?, "tasks")?;
    parse_toml(&stripped, "mise.toml")
}

fn build_mise(
    existing: &str,
    all_packs: &[Pack],
    manifest_packs: &[Pack],
    targets: &[(Target, Vec<Pack>)],
    warnings: &mut Vec<String>,
) -> Result<String> {
    let desired_tools = merge_tools(all_packs, warnings);
    let base = base_mise(existing)?;
    let project_tools = as_map(base.get("tools"));
    let project_tasks = as_map(base.get("tasks"));

    let mut tools = Table::new();
    for (key, value) in &desired_tools {
        if project_tools.contains_key(key) {
            warnings.push(format!(
                "Tool \"{key}\" is already set in the project; keeping the project version"
            ));
            continue;
        }
        tools.insert(key.clone(), value.clone());
    }

    let mut tasks = Table::new();
    let mut owners = HashMap::new();
    merge_practice_tasks(manifest_packs, &mut tasks, &mut owners)?;
    for (target, packs) in targets {
        merge_target_tasks(packs, target, &mut tasks, &mut owners)?;
    }

    let mut checks: Vec<String> = Vec::new();
    for pack in all_packs {
        for check in &pack.checks {
            if !checks.contains(check) {
                checks.push(check.clone());
            }
        }
    }
    for check in &checks {
        if !tasks.contains_key(check) {
            bail!("A pack declares check \"{check}\" but no such task exists");
        }
    }
    if !checks.is_empty() {
        let mut task = Table::new();
        task.insert(
            "description".to_string(),
            Value::String("Check the project".to_string()),
        );
        task.insert(
            "depends".to_string(),
            Value::Array(
                checks
                    .iter()
                    .map(|check| Value::String(check.clone()))
                    .collect(),
            ),
        );
        tasks.insert("harness:check".to_string(), Value::Table(task));
    }

    for name in tasks.keys() {
        if project_tasks.contains_key(name) {
            bail!("Task \"{name}\" is already declared in the project mise.toml");
        }
    }

    let mut text = existing.to_string();
    if !tools.is_empty() {
        text = insert_tools_region(&text, &serialize_tools(&tools)?)?;
    }
    let task_region = serialize_tasks(&tasks)?;
    if !task_region.is_empty() {
        text = replace_hash_region(&text, "tasks", &task_region)?;
    }
    text = ensure_newline(&text);
    parse_toml(&text, "mise.toml (sync result)")?;
    Ok(text)
}

fn collect_skills(packs: &[Pack]) -> Result<Vec<SkillCopy>> {
    let mut by_name: HashMap<String, PathBuf> = HashMap::new();
    for pack in packs {
        for source in &pack.skills {
            let name = source
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if let Some(previous) = by_name.get(&name) {
                bail!(
                    "Skill \"{name}\" is in two packs: {} and {}",
                    previous.display(),
                    source.display()
                );
            }
            by_name.insert(name, source.clone());
        }
    }
    let mut names: Vec<String> = by_name.keys().cloned().collect();
    names.sort();
    Ok(names
        .into_iter()
        .map(|name| SkillCopy {
            source: by_name[&name].clone(),
            destination: PathBuf::new(),
            name,
        })
        .collect())
}

pub fn build_plan(repo: &Path, project: &Path) -> Result<Plan> {
    let manifest = load_manifest(project)?;
    let core = load_pack(repo, PackKind::Core, "core")?;
    let mut practices = Vec::new();
    for id in &manifest.packs {
        practices.push(load_pack(repo, PackKind::Practice, id)?);
    }
    let mut targets: Vec<(Target, Vec<Pack>)> = Vec::new();
    for target in &manifest.targets {
        targets.push((
            target.clone(),
            vec![
                load_pack(repo, PackKind::Direction, &target.direction)?,
                load_pack(repo, PackKind::Language, &target.language)?,
            ],
        ));
    }
    let mut all_packs = vec![core.clone()];
    all_packs.extend(practices.iter().cloned());
    for (_, packs) in &targets {
        all_packs.extend(packs.iter().cloned());
    }

    let mut warnings = Vec::new();
    let mut texts = Vec::new();

    let root_targets: Vec<&(Target, Vec<Pack>)> = targets
        .iter()
        .filter(|(target, _)| target.dir == ".")
        .collect();
    let nested_targets: Vec<&(Target, Vec<Pack>)> = targets
        .iter()
        .filter(|(target, _)| target.dir != ".")
        .collect();

    let root_path = project.join("AGENTS.md");
    let root_existing = read_text(&root_path)?;
    let mut root_packs = vec![core];
    root_packs.extend(practices.iter().cloned());
    for (_, packs) in &root_targets {
        root_packs.extend(packs.iter().cloned());
    }
    texts.push(TextFile {
        path: root_path,
        content: compose_agents(
            root_existing.as_deref(),
            "Project rules",
            &pack_blocks(&root_packs),
        )?,
    });

    for (target, packs) in &nested_targets {
        let path = project.join(&target.dir).join("AGENTS.md");
        let existing = read_text(&path)?;
        texts.push(TextFile {
            path,
            content: compose_agents(
                existing.as_deref(),
                &format!("Rules for {}", target.dir),
                &pack_blocks(packs),
            )?,
        });
    }

    let mise_path = project.join("mise.toml");
    let mise_existing = read_text(&mise_path)?.unwrap_or_default();
    texts.push(TextFile {
        path: mise_path,
        content: build_mise(
            &mise_existing,
            &all_packs,
            &practices,
            &targets,
            &mut warnings,
        )?,
    });

    let mut skills = collect_skills(&all_packs)?;
    for skill in &mut skills {
        skill.destination = project.join(".agents").join("skills").join(&skill.name);
    }

    let mut trees = Vec::new();
    for pack in &all_packs {
        for source in &pack.files {
            trees.push(TreeCopy {
                source: source.clone(),
                destination: project.to_path_buf(),
            });
        }
    }

    Ok(Plan {
        texts,
        skills,
        trees,
        warnings,
    })
}

fn apply_texts(plan: &Plan, check: bool) -> Result<Vec<Change>> {
    let mut changes = Vec::new();
    for file in &plan.texts {
        let existing = read_text(&file.path)?;
        if existing.as_deref() == Some(file.content.as_str()) {
            changes.push(Change {
                path: file.path.clone(),
                status: ChangeStatus::Unchanged,
            });
            continue;
        }
        changes.push(Change {
            path: file.path.clone(),
            status: if existing.is_none() {
                ChangeStatus::Created
            } else {
                ChangeStatus::Updated
            },
        });
        if !check {
            write_text(&file.path, &file.content)?;
        }
    }
    Ok(changes)
}

fn apply_skills(plan: &Plan, check: bool) -> Result<Vec<Change>> {
    let mut changes = Vec::new();
    for skill in &plan.skills {
        if dirs_equal(&skill.source, &skill.destination)? {
            changes.push(Change {
                path: skill.destination.clone(),
                status: ChangeStatus::Unchanged,
            });
            continue;
        }
        changes.push(Change {
            path: skill.destination.clone(),
            status: if path_exists(&skill.destination) {
                ChangeStatus::Updated
            } else {
                ChangeStatus::Created
            },
        });
        if !check {
            copy_dir(&skill.source, &skill.destination)?;
        }
    }
    Ok(changes)
}

fn apply_trees(plan: &Plan, check: bool) -> Result<Vec<Change>> {
    let mut changes = Vec::new();
    for tree in &plan.trees {
        for relative in list_files(&tree.source)? {
            let source = join(&tree.source, &relative);
            let destination = join(&tree.destination, &relative);
            let left = fs::read(&source)?;
            let right = match fs::read(&destination) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => return Err(error.into()),
            };
            if right.as_deref() == Some(left.as_slice()) {
                changes.push(Change {
                    path: destination,
                    status: ChangeStatus::Unchanged,
                });
                continue;
            }
            let destination_for_write = destination.clone();
            changes.push(Change {
                path: destination,
                status: if right.is_none() {
                    ChangeStatus::Created
                } else {
                    ChangeStatus::Updated
                },
            });
            if !check {
                write_text(&destination_for_write, &String::from_utf8_lossy(&left))?;
            }
        }
    }
    Ok(changes)
}

pub fn run_sync(repo: &Path, project: &Path, check: bool) -> Result<SyncResult> {
    let plan = build_plan(repo, project)?;
    let mut changes = Vec::new();
    changes.extend(apply_texts(&plan, check)?);
    changes.extend(apply_skills(&plan, check)?);
    changes.extend(apply_trees(&plan, check)?);
    let changed = changes
        .iter()
        .any(|change| !matches!(change.status, ChangeStatus::Unchanged));
    Ok(SyncResult {
        changes,
        warnings: plan.warnings,
        changed,
    })
}

pub fn relative_path(path: &Path, project: &Path) -> String {
    display_path(path, project)
}
