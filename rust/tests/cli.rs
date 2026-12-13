use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

fn lint(dir: &Path, args: &[&str], source: &str, status: i32) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vinter"))
        .args(args)
        .current_dir(dir)
        .env("HOME", dir.join("home"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    output
}

#[test]
fn checks_buffers_directories_and_config_precedence() {
    let dir = std::env::temp_dir().join(format!("vinter-cli-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("home")).unwrap();
    let dirty = "vim9script\nvar count = 0\n";
    lint(&dir, &["missing.vim"], "", 1);
    let output = lint(&dir, &["--stdio"], "vim9script\nvar count: number = 0\n", 0);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        "No issues found in stdin"
    );
    fs::write(
        dir.join("home/.vinter"),
        "ignore_rules: [missing-type-annotation]",
    )
    .unwrap();
    lint(&dir, &["--stdio"], dirty, 0);
    fs::write(dir.join(".vinter"), "ignore_rules: []").unwrap();
    fs::create_dir(dir.join("vendor")).unwrap();
    fs::write(dir.join("vendor/skip.vim"), dirty).unwrap();
    fs::write(dir.join("main.vim"), dirty).unwrap();
    let output = lint(&dir, &[".", "--format=json", "--exclude=vendor"], "", 1);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["metadata"]["engine"], "rust");
    assert_eq!(report["summary"]["inspected_file_count"], 1);
    assert_eq!(report["summary"]["offense_count"], 1);
    let offense = &report["files"][0]["offenses"][0];
    assert_eq!(offense["cop_name"], "missing-type-annotation");
    assert_eq!(offense["location"]["line"], 2);
    fs::remove_dir_all(dir).unwrap();
}
