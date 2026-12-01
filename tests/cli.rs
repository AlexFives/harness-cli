use std::process::Command;

use tempfile::TempDir;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_harness")
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

#[test]
fn unknown_command_exits_two() {
    let output = Command::new(bin()).arg("nope").output().expect("run");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("unknown command"));
}

#[test]
fn version_exits_zero() {
    let output = Command::new(bin()).arg("version").output().expect("run");
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("harness "));
}

#[test]
fn init_without_targets_exits_two() {
    let project = TempDir::new().expect("tempdir");
    let output = Command::new(bin())
        .arg("init")
        .arg("--project")
        .arg(project.path())
        .arg("--repo")
        .arg(project.path())
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("at least one --target"));
}

#[test]
fn sync_without_manifest_exits_one() {
    let project = TempDir::new().expect("tempdir");
    let output = Command::new(bin())
        .arg("sync")
        .arg("--project")
        .arg(project.path())
        .arg("--repo")
        .arg(project.path())
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("harness.toml"));
}
