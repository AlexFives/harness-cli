use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

use harness_cli::doctor;
use harness_cli::fsutil::{path_exists, read_text, write_text};
use harness_cli::packs::{load_pack, missing_repo_error, PackKind};
use harness_cli::sync::{build_plan, relative_path, run_sync, ChangeStatus, SyncResult};
use harness_cli::toml_text::json_string;

#[derive(Debug)]
struct UsageError(String);

impl std::fmt::Display for UsageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for UsageError {}

fn usage<T>(message: impl Into<String>) -> Result<T> {
    Err(anyhow::Error::new(UsageError(message.into())))
}

const HELP: &str = "\
harness — apply harness packs to a project

Usage:
  harness init  --project <dir> (--profile <name> | --pack <id> --target <dir:direction:language>)
  harness sync  --project <dir> [--check]
  harness check --project <dir>
  harness compose --project <dir> [--target <dir>]
  harness doctor
  harness version

Global options:
  --repo <dir>   harness checkout (default: HARNESS_REPO or auto-detect)
";

fn main() {
    if let Err(error) = run() {
        eprintln!("harness: {error}");
        let code = if error.downcast_ref::<UsageError>().is_some() {
            2
        } else {
            1
        };
        std::process::exit(code);
    }
}

fn run() -> Result<()> {
    let mut repo: Option<String> = None;
    let mut args: Vec<String> = Vec::new();
    let mut source = std::env::args().skip(1);
    while let Some(arg) = source.next() {
        if arg == "--repo" {
            repo = source.next();
        } else {
            args.push(arg);
        }
    }
    let Some(command) = args.first() else {
        print!("{HELP}");
        return Ok(());
    };
    let rest = &args[1..];
    match command.as_str() {
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("harness {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "init" => init(rest, repo.as_deref()),
        "sync" => sync_command(rest, repo.as_deref(), false),
        "check" => sync_command(rest, repo.as_deref(), true),
        "compose" => compose(rest, repo.as_deref()),
        "doctor" => doctor_command(repo.as_deref()),
        other => usage(format!("unknown command \"{other}\"")),
    }
}

fn value_of(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn values_of(args: &[String], name: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] == name {
            if let Some(value) = args.get(index + 1) {
                values.push(value.clone());
                index += 2;
                continue;
            }
        }
        index += 1;
    }
    values
}

fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|arg| arg == name)
}

fn resolve_repo(explicit: Option<&str>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        let path = PathBuf::from(path);
        if !path_exists(&path) {
            bail!("No harness repository at {}", path.display());
        }
        return Ok(path);
    }
    if let Ok(path) = std::env::var("HARNESS_REPO") {
        let path = PathBuf::from(path);
        if path_exists(&path.join("core").join("pack.toml")) {
            return Ok(path);
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.extend(cwd.ancestors().map(Path::to_path_buf));
    }
    if let Ok(executable) = std::env::current_exe() {
        candidates.extend(executable.ancestors().map(Path::to_path_buf));
    }
    for candidate in candidates {
        if path_exists(&candidate.join("core").join("pack.toml"))
            && path_exists(&candidate.join("practices"))
        {
            return Ok(candidate);
        }
    }
    Err(missing_repo_error())
}

fn project_path(args: &[String]) -> PathBuf {
    value_of(args, "--project")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn print_result(result: &SyncResult, project: &Path, check: bool) {
    for warning in &result.warnings {
        eprintln!("warning: {warning}");
    }
    for change in &result.changes {
        if matches!(change.status, ChangeStatus::Unchanged) && !check {
            continue;
        }
        println!(
            "{}\t{}",
            change.status.as_str(),
            relative_path(&change.path, project)
        );
    }
}

fn sync_command(args: &[String], repo: Option<&str>, force_check: bool) -> Result<()> {
    let repo = resolve_repo(repo)?;
    let project = project_path(args);
    let check = force_check || flag(args, "--check");
    let result = run_sync(&repo, &project, check)?;
    print_result(&result, &project, check);
    if check && result.changed {
        eprintln!("harness: project differs from packs");
        std::process::exit(1);
    }
    if check {
        println!("harness: project matches packs");
    }
    Ok(())
}

fn compose(args: &[String], repo: Option<&str>) -> Result<()> {
    let repo = resolve_repo(repo)?;
    let project = project_path(args);
    let target = value_of(args, "--target");
    let plan = build_plan(&repo, &project)?;
    let expected = match &target {
        Some(target) => project.join(target).join("AGENTS.md"),
        None => project.join("AGENTS.md"),
    };
    let Some(file) = plan.texts.iter().find(|file| file.path == expected) else {
        bail!(
            "No AGENTS.md for \"{}\"",
            target.unwrap_or_else(|| "root".to_string())
        );
    };
    print!("{}", file.content);
    Ok(())
}

fn init(args: &[String], repo: Option<&str>) -> Result<()> {
    let repo = resolve_repo(repo)?;
    let project = project_path(args);
    let manifest_path = project.join("harness.toml");
    if path_exists(&manifest_path) {
        bail!("{} already exists", manifest_path.display());
    }
    let content = match value_of(args, "--profile") {
        Some(profile) => {
            let path = repo.join("profiles").join(format!("{profile}.toml"));
            let Some(text) = read_text(&path)? else {
                bail!("No profile \"{profile}\" at {}", path.display());
            };
            text
        }
        None => {
            let packs = values_of(args, "--pack");
            let raw_targets = values_of(args, "--target");
            if raw_targets.is_empty() {
                return usage("init needs --profile or at least one --target");
            }
            let mut text = String::new();
            let packs: Vec<String> = packs.iter().map(|pack| json_string(pack)).collect();
            text.push_str(&format!("packs = [{}]\n", packs.join(", ")));
            for raw in raw_targets {
                let parts: Vec<&str> = raw.split(':').collect();
                if parts.len() != 3 || parts.iter().any(|part| part.trim().is_empty()) {
                    return usage(format!("target \"{raw}\" must be dir:direction:language"));
                }
                text.push_str(&format!(
                    "\n[[targets]]\ndir = {}\ndirection = {}\nlanguage = {}\n",
                    json_string(parts[0]),
                    json_string(parts[1]),
                    json_string(parts[2])
                ));
            }
            text
        }
    };
    write_text(&manifest_path, &content)?;
    println!("created\t{}", relative_path(&manifest_path, &project));
    if flag(args, "--no-sync") {
        return Ok(());
    }
    let result = run_sync(&repo, &project, false)?;
    print_result(&result, &project, false);
    Ok(())
}

fn doctor_command(repo: Option<&str>) -> Result<()> {
    let repo = resolve_repo(repo)?;
    let problems = doctor::validate_all(&repo)?;
    for problem in &problems {
        eprintln!("error: {problem}");
    }
    if !problems.is_empty() {
        std::process::exit(1);
    }
    Ok(())
}

#[allow(dead_code)]
fn ensure_pack(repo: &Path, kind: PackKind, id: &str) -> Result<()> {
    load_pack(repo, kind, id)?;
    Ok(())
}
