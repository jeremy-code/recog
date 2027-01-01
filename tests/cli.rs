use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

#[test]
fn prints_help() {
    Command::cargo_bin("recog")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Static file code generator"));
}

#[test]
fn stdin_to_stdout_implicit_and_dash() {
    let input = include_str!("fixtures/example.md");
    let expected = include_str!("fixtures/example.md");

    Command::cargo_bin("recog").unwrap().write_stdin(input).assert().success().stdout(expected);
    Command::cargo_bin("recog")
        .unwrap()
        .arg("-")
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);
}

#[test]
fn file() {
    let dir = tempdir().expect("create tempdir");
    let input_path = dir.path().join("in.md");

    std::fs::write(&input_path, include_str!("fixtures/example.md")).unwrap();

    let expected = include_str!("fixtures/example.md");

    Command::cargo_bin("recog").unwrap().arg(&input_path).assert().success().stdout(expected);
}
