//! Integration tests for the `seekr` binary.

use assert_cmd::Command;
use predicates::prelude::*;
use std::io::Write;

fn sample() -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    writeln!(f, "the quick brown fox").unwrap();
    writeln!(f, "jumps over the lazy dog").unwrap();
    writeln!(f, "ERROR: something broke").unwrap();
    f
}

#[test]
fn finds_a_match_and_exits_zero() {
    let f = sample();
    Command::cargo_bin("seekr")
        .unwrap()
        .args(["--no-color", "fox", f.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("quick brown fox"));
}

#[test]
fn no_match_exits_one() {
    let f = sample();
    Command::cargo_bin("seekr")
        .unwrap()
        .args(["--no-color", "zzzzz", f.path().to_str().unwrap()])
        .assert()
        .code(1);
}

#[test]
fn case_insensitive() {
    let f = sample();
    Command::cargo_bin("seekr")
        .unwrap()
        .args(["--no-color", "-i", "error", f.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("ERROR"));
}

#[test]
fn count_mode() {
    let f = sample();
    Command::cargo_bin("seekr")
        .unwrap()
        .args(["--no-color", "-c", "the", f.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("2"));
}

#[test]
fn invalid_regex_exits_two() {
    Command::cargo_bin("seekr")
        .unwrap()
        .args(["--no-color", "(unclosed"])
        .write_stdin("anything")
        .assert()
        .code(2);
}
