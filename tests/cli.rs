use assert_cmd::Command;
use predicates::prelude::*;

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
