//! End-to-end tests for temporary preview lifetime.
//!
//! These drive the real binary because the difference between the default and
//! `--ephemeral` behaviour only shows up *after* the process exits.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Run the binary against a markdown file with `--no-open` and return the
/// preview path it printed.
fn run_preview(markdown_file: &Path, extra_args: &[&str]) -> PathBuf {
    let output = Command::new(env!("CARGO_BIN_EXE_md-web-view"))
        .arg("--no-open")
        .args(extra_args)
        .arg(markdown_file)
        .output()
        .expect("failed to run md-web-view");

    assert!(
        output.status.success(),
        "md-web-view failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Write a small markdown file inside `dir` and return its path.
fn write_markdown(dir: &Path) -> PathBuf {
    let md_file = dir.join("test.md");
    fs::write(&md_file, "# Heading\n\nBody text\n").unwrap();
    md_file
}

#[test]
fn temp_preview_outlives_the_process_by_default() {
    let dir = tempfile::TempDir::new().unwrap();
    let md_file = write_markdown(dir.path());

    let preview = run_preview(&md_file, &[]);

    assert!(
        preview.exists(),
        "preview should still exist at {} after the process exits",
        preview.display()
    );
    assert!(fs::read_to_string(&preview)
        .unwrap()
        .contains("<h1>Heading</h1>"));

    // This one is ours to clean up: nothing else will during the test run.
    fs::remove_dir_all(preview.parent().unwrap()).unwrap();
}

#[test]
fn ephemeral_preview_is_deleted_when_the_process_exits() {
    let dir = tempfile::TempDir::new().unwrap();
    let md_file = write_markdown(dir.path());

    let preview = run_preview(&md_file, &["--ephemeral"]);

    assert!(
        !preview.exists(),
        "ephemeral preview should be gone, but {} still exists",
        preview.display()
    );
    assert!(!preview.parent().unwrap().exists());
}

#[test]
fn ephemeral_short_flag_matches_long_flag() {
    let dir = tempfile::TempDir::new().unwrap();
    let md_file = write_markdown(dir.path());

    let preview = run_preview(&md_file, &["-e"]);

    assert!(!preview.exists());
}
