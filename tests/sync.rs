use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use toml::Value;

use qarness_cli::sync::run_sync;
use qarness_cli::toml_text::parse_toml;

fn repo() -> PathBuf {
    if let Ok(path) = std::env::var("HARNESS_TEST_REPO") {
        return PathBuf::from(path);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("parent")
        .join("qarness")
}

const DEFAULT_MANIFEST: &str = r#"packs = ["spec-driven", "contract-first", "docs-quality"]

[[targets]]
dir = "backend"
direction = "backend"
language = "rust"

[[targets]]
dir = "frontend"
direction = "frontend"
language = "typescript"
"#;

fn project(manifest: &str, extra: &[(&str, &str)]) -> TempDir {
    let root = tempfile::tempdir().expect("tempdir");
    fs::write(root.path().join("harness.toml"), manifest).expect("manifest");
    for (path, content) in extra {
        let full = root.path().join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("parent dir");
        }
        fs::write(full, content).expect("extra file");
    }
    root
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("read")
}

fn mise_tasks(root: &Path) -> toml::Table {
    let text = read(&root.join("mise.toml"));
    let data = parse_toml(&text, "mise.toml").expect("mise");
    data.get("tasks")
        .and_then(Value::as_table)
        .cloned()
        .expect("tasks")
}

#[test]
fn composes_agents_mise_and_skills() {
    let root = project(DEFAULT_MANIFEST, &[]);
    let result = run_sync(&repo(), root.path(), false).expect("sync");
    assert!(result.changed);

    let agents = read(&root.path().join("AGENTS.md"));
    assert!(agents.contains("## Change order"));
    assert!(agents.contains("## Specs"));
    assert!(agents.contains("## Contracts"));

    let backend = read(&root.path().join("backend").join("AGENTS.md"));
    assert!(backend.contains("## Backend"));
    assert!(backend.contains("## Rust"));

    let frontend = read(&root.path().join("frontend").join("AGENTS.md"));
    assert!(frontend.contains("## Frontend"));
    assert!(frontend.contains("## TypeScript"));

    let mise_text = read(&root.path().join("mise.toml"));
    let mise = parse_toml(&mise_text, "mise.toml").expect("mise");
    let tools = mise.get("tools").and_then(Value::as_table).expect("tools");
    assert_eq!(tools["node"].as_str(), Some("24.22.3"));
    assert_eq!(
        tools["rust"].get("version").and_then(Value::as_str),
        Some("1.100.0")
    );
    let tasks = mise_tasks(root.path());
    assert_eq!(
        tasks["ts:check"].get("run").and_then(Value::as_str),
        Some("pnpm --dir frontend run check")
    );
    let depends = tasks["harness:check"]
        .get("depends")
        .and_then(Value::as_array)
        .expect("depends");
    let depends: Vec<&str> = depends.iter().filter_map(Value::as_str).collect();
    assert_eq!(
        depends,
        vec!["contract:check", "docs:check", "rust:check", "ts:check"]
    );

    assert!(root
        .path()
        .join(".agents/skills/contract-change/SKILL.md")
        .exists());
}

#[test]
fn sync_is_idempotent_and_keeps_project_text() {
    let root = project(
        DEFAULT_MANIFEST,
        &[("AGENTS.md", "# Project\n\nOwn rules.\n")],
    );
    run_sync(&repo(), root.path(), false).expect("sync");
    let first = read(&root.path().join("AGENTS.md"));
    assert!(first.contains("Own rules."));
    assert!(
        first.find("<!-- harness:begin blocks -->").unwrap() > first.find("# Project").unwrap()
    );

    let second = run_sync(&repo(), root.path(), false).expect("sync");
    assert!(!second.changed);
    assert_eq!(read(&root.path().join("AGENTS.md")), first);
}

#[test]
fn keeps_project_tool_version_and_warns() {
    let root = project(
        DEFAULT_MANIFEST,
        &[("mise.toml", "[tools]\nrust = \"1.99.0\"\n")],
    );
    let result = run_sync(&repo(), root.path(), false).expect("sync");
    assert!(result
        .warnings
        .iter()
        .any(|warning| warning.contains("rust")));
    let mise = parse_toml(&read(&root.path().join("mise.toml")), "mise").expect("mise");
    let tools = mise.get("tools").and_then(Value::as_table).expect("tools");
    assert_eq!(tools["rust"].as_str(), Some("1.99.0"));
    assert_eq!(tools["node"].as_str(), Some("24.22.3"));
}

#[test]
fn check_reports_drift_without_writing() {
    let root = project(DEFAULT_MANIFEST, &[]);
    run_sync(&repo(), root.path(), false).expect("sync");
    let agents_path = root.path().join("AGENTS.md");
    let before = read(&agents_path);
    fs::write(
        &agents_path,
        before.replace("## Change order", "## Manual edit"),
    )
    .expect("write");

    let result = run_sync(&repo(), root.path(), true).expect("check");
    assert!(result.changed);
    assert!(read(&agents_path).contains("## Manual edit"));

    run_sync(&repo(), root.path(), false).expect("sync");
    let after = run_sync(&repo(), root.path(), true).expect("check");
    assert!(!after.changed);
    assert!(read(&agents_path).contains("## Change order"));
}

#[test]
fn composes_python_project_at_root() {
    let manifest = r#"packs = ["spec-driven", "docs-quality", "testing"]

[[targets]]
dir = "."
direction = "cli"
language = "python"
"#;
    let root = project(manifest, &[]);
    run_sync(&repo(), root.path(), false).expect("sync");
    let agents = read(&root.path().join("AGENTS.md"));
    assert!(agents.contains("## CLI"));
    assert!(agents.contains("## Python"));
    assert!(agents.contains("## Testing"));

    let tasks = mise_tasks(root.path());
    let depends = tasks["python:check"]
        .get("depends")
        .and_then(Value::as_array)
        .expect("depends");
    let depends: Vec<&str> = depends.iter().filter_map(Value::as_str).collect();
    assert_eq!(depends, vec!["python:coverage"]);
    assert!(tasks["python:coverage"]
        .get("run")
        .and_then(Value::as_str)
        .unwrap()
        .contains("--cov-fail-under=90"));
}

#[test]
fn observability_blocks_compose_in_any_combination() {
    let blocks = [
        ("observability-logs", "## Logs", "log-event"),
        ("observability-metrics", "## Metrics", "metric-design"),
        ("observability-traces", "## Traces", "span-instrumentation"),
    ];
    for mask in 0..(1 << blocks.len()) {
        let enabled: Vec<&str> = blocks
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1 << index) != 0)
            .map(|(_, block)| block.0)
            .collect();
        let list: Vec<String> = enabled.iter().map(|pack| format!("\"{pack}\"")).collect();
        let manifest = format!(
            "packs = [{}]\n\n[[targets]]\ndir = \".\"\ndirection = \"cli\"\nlanguage = \"python\"\n",
            list.join(", ")
        );
        let root = project(&manifest, &[]);
        run_sync(&repo(), root.path(), false).expect("sync");
        let agents = read(&root.path().join("AGENTS.md"));
        let lines: Vec<&str> = agents.lines().collect();
        for (pack, heading, skill) in blocks {
            let selected = enabled.contains(&pack);
            assert_eq!(lines.contains(&heading), selected, "{pack} in {enabled:?}");
            assert_eq!(
                root.path()
                    .join(".agents")
                    .join("skills")
                    .join(skill)
                    .join("SKILL.md")
                    .exists(),
                selected,
                "{skill} in {enabled:?}"
            );
        }
    }
}
