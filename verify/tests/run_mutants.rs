// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>
// Written for this crate (not ported from upstream S2).

//! The rules of the mutant campaign's runner, `run-mutants.sh` (spec 016,
//! `contracts/mutant-campaign.md`): each mutant's outcome, the exit status, the table in
//! `MUTANTS.md`, and the logs.
//!
//! Each test builds a small git repository of its own, with a copy of the runner, a dummy
//! `core/` and stand-ins for `run-verify.sh` and `cargo`. The last word a stand-in is given,
//! the harness or the test, says how the check ends. No proof runs and nothing is compiled.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// One test at a time. A test that starts a process while another is still writing a stand-in
/// can hold that file open for a moment, and running it then fails ("text file busy").
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Stands in for `run-verify.sh`: prints `<harness> <status> <time>`, as its report does.
/// Without the defect in `core/` it prints no status, which the runner takes for an error.
const RUN_VERIFY: &str = r#"#!/bin/sh
for h; do :; done
grep -q defect ../core/value || exit 1
case "$h" in
    *::detected*) echo "$h FAILED 1.0s" ;;
    *::returns*) echo "$h RETURNS 1.0s" ;;
    *::missed*) echo "$h SUCCESSFUL 1.0s" ;;
    *::known*) echo "$h KNOWN-TIMEOUT 1.0s" ;;
    *::timeout*) echo "$h TIMEOUT 1.0s" ;;
    *::oom*) echo "$h OOM 1.0s" ;;
esac
"#;

/// Stands in for `cargo`: prints the `test result` lines of `cargo test`.
const CARGO: &str = r#"#!/bin/sh
for t; do :; done
grep -q defect value || exit 1
case "$t" in
    detected*) echo "test result: ok. 1 passed; 0 failed"
               echo "test result: FAILED. 0 passed; 1 failed" ;;
    missed*) echo "test result: ok. 1 passed; 0 failed" ;;
    *) echo "error: no test target named '$t'" ;;
esac
"#;

/// The defect, and a patch that does not apply.
const DEFECT: &str = "diff --git a/core/value b/core/value
--- a/core/value
+++ b/core/value
@@ -1 +1 @@
-right
+defect
";
const STALE: &str = "diff --git a/core/value b/core/value
--- a/core/value
+++ b/core/value
@@ -1 +1 @@
-gone
+defect
";

struct Campaign {
    root: PathBuf,
    _turn: MutexGuard<'static, ()>,
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn write_executable(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

impl Campaign {
    fn new(name: &str) -> Campaign {
        let turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("run-mutants")
            .join(name);
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        for dir in ["bin", "core/sub", "verify/mutants"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("core/value"), "right\n").unwrap();
        fs::write(root.join("core/sub/value"), "right\n").unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("run-mutants.sh"),
            root.join("verify/run-mutants.sh"),
        )
        .unwrap();
        write_executable(&root.join("verify/run-verify.sh"), RUN_VERIFY);
        write_executable(&root.join("bin/cargo"), CARGO);
        let campaign = Campaign { root, _turn: turn };
        for args in [
            &["init", "-q"][..],
            &["add", "core"],
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-q",
                "-m",
                "the library",
            ],
        ] {
            let run = campaign.command("git", args);
            assert_eq!(run.code, Some(0), "git {args:?}: {}", run.stderr);
        }
        campaign
    }

    /// Runs a program in the repository, away from the caller's git settings and repository.
    fn command(&self, program: &str, args: &[&str]) -> Run {
        let mut command = Command::new(program);
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove(key);
            }
        }
        let path = std::env::var("PATH").unwrap();
        let output = command
            .args(args)
            .current_dir(&self.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("PATH", format!("{}/bin:{path}", self.root.display()))
            .output()
            .unwrap();
        Run {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn mutant(&self, id: &str, headers: &str, diff: &str) {
        fs::write(
            self.root.join(format!("verify/mutants/{id}-x.patch")),
            format!("Mutant: {id}\n{headers}\n\n{diff}"),
        )
        .unwrap();
    }

    fn run(&self, ids: &[&str]) -> Run {
        let mut args = vec!["verify/run-mutants.sh"];
        args.extend(ids);
        self.command("bash", &args)
    }

    fn table(&self) -> String {
        fs::read_to_string(self.root.join("verify/MUTANTS.md")).unwrap()
    }
}

/// `(what, headers, outcome)`, where the headers select the checks.
const CASES: [(&str, &str, &str); 19] = [
    ("a harness fails", "Expect-Fail: m::detected", "killed"),
    (
        "a should_panic harness returns",
        "Expect-Fail: m::returns",
        "killed",
    ),
    ("a test fails", "Test: core detected", "killed"),
    (
        "every check fails",
        "Expect-Fail: m::detected, m::detected_2\nTest: core detected",
        "killed",
    ),
    (
        "detected, then a known time-out",
        "Expect-Fail: m::detected m::known",
        "killed",
    ),
    (
        "a known time-out, then detected",
        "Expect-Fail: m::known m::detected",
        "killed",
    ),
    (
        "detected by a test, with a known time-out",
        "Expect-Fail: m::known\nTest: core detected",
        "killed",
    ),
    (
        "only known time-outs",
        "Expect-Fail: m::known m::known_2",
        "no-verdict",
    ),
    ("a harness passes", "Expect-Fail: m::missed", "survived"),
    ("a test passes", "Test: core missed", "survived"),
    (
        "missed, then detected",
        "Expect-Fail: m::missed m::detected",
        "survived",
    ),
    (
        "missed by a test, detected by a harness",
        "Expect-Fail: m::detected\nTest: core missed",
        "survived",
    ),
    (
        "a known time-out, then missed",
        "Expect-Fail: m::known m::missed",
        "survived",
    ),
    (
        "detected, then a time-out",
        "Expect-Fail: m::detected m::timeout",
        "error",
    ),
    (
        "out of memory, then detected",
        "Expect-Fail: m::oom m::detected",
        "error",
    ),
    (
        "missed, then no result",
        "Expect-Fail: m::missed m::silent",
        "error",
    ),
    (
        "a test that does not run, and a harness that fails",
        "Expect-Fail: m::detected\nTest: core no_such_test",
        "error",
    ),
    ("no check", "Expect-Fail:", "error"),
    (
        "a known time-out, then no result",
        "Expect-Fail: m::known m::silent",
        "error",
    ),
];

/// Every combination of check results gives its outcome, and the run passes only when no
/// mutant survives and none ends in an error. Each mutant runs alone, so that no failure
/// hides behind another's exit status.
#[test]
fn outcomes_and_exit_status() {
    let campaign = Campaign::new("outcomes");
    let mut wrong = Vec::new();
    let mut check = |what: &str, id: &str, outcome: &str| {
        let run = campaign.run(&[id]);
        let code = i32::from(matches!(outcome, "survived" | "error"));
        let count = |o: &str| i32::from(o == outcome);
        let expected = format!(
            "{id} {outcome}\nrun-mutants: {} killed, {} survived, {} no-verdict, {} error\n",
            count("killed"),
            count("survived"),
            count("no-verdict"),
            count("error"),
        );
        if run.stdout != expected || run.code != Some(code) {
            wrong.push(format!(
                "{what}: expected {outcome}, exit {code}; got exit {:?}\n{}{}",
                run.code, run.stdout, run.stderr
            ));
        }
    };
    for (i, (what, headers, outcome)) in CASES.iter().enumerate() {
        let id = format!("M-{:03}", i + 1);
        campaign.mutant(&id, headers, DEFECT);
        check(what, &id, outcome);
    }
    campaign.mutant("M-900", "Expect-Fail: m::detected", STALE);
    check("a patch that does not apply", "M-900", "error");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A selection that matches nothing runs nothing, and says so.
#[test]
fn a_wrong_selection_is_refused() {
    let campaign = Campaign::new("selection");
    campaign.mutant("M-001", "Expect-Fail: m::detected", DEFECT);
    let run = campaign.run(&["M-001", "M-2*"]);
    assert_eq!(run.code, Some(2), "{}", run.stderr);
    assert_eq!(run.stdout, "");
}

/// The table shows proofs and tests in columns of their own, and keeps the outcome of a
/// mutant that did not run, whether its row has the `Test` column yet or not.
#[test]
fn the_table_of_mutants() {
    let campaign = Campaign::new("table");
    let headers =
        |defect: &str, checks: &str| format!("Targets: P-X-01\n{checks}\nDefect: {defect}");
    campaign.mutant(
        "M-001",
        &headers("a || b", "Expect-Fail: m::detected"),
        DEFECT,
    );
    campaign.mutant(
        "M-002",
        &headers(
            "two tests",
            "Expect-Fail:\nTest: core detected\nTest: core --lib detected_2",
        ),
        DEFECT,
    );
    campaign.mutant(
        "M-003",
        &headers("old row", "Expect-Fail: m::known"),
        DEFECT,
    );
    campaign.mutant(
        "M-004",
        &headers("new row", "Expect-Fail: m::known"),
        DEFECT,
    );
    campaign.mutant("M-005", &headers("no row", "Expect-Fail: m::known"), DEFECT);
    fs::write(
        campaign.root.join("verify/MUTANTS.md"),
        "| M-003 | old row | P-X-01 | `m::known` | survived |\n\
         | M-004 | new row | P-X-01 | `m::known` | – | killed |\n",
    )
    .unwrap();
    let run = campaign.run(&["M-001", "M-002"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let table = campaign.table();
    let rows: Vec<&str> = table.lines().filter(|l| l.starts_with('|')).collect();
    assert_eq!(
        rows,
        [
            "| Id | Defect | Targets | Expect-Fail | Test | Outcome |",
            "|----|--------|---------|-------------|------|---------|",
            r"| M-001 | a \|\| b | P-X-01 | `m::detected` | – | killed |",
            "| M-002 | two tests | P-X-01 | – | `core detected; core --lib detected_2` | killed |",
            "| M-003 | old row | P-X-01 | `m::known` | – | survived |",
            "| M-004 | new row | P-X-01 | `m::known` | – | killed |",
            "| M-005 | no row | P-X-01 | `m::known` | – | not-run |",
        ]
    );
}

/// Every check leaves a log of its own, under a name that can be uploaded from CI (no `:`, for
/// one), and a message that names a log names the right file.
#[test]
fn the_logs() {
    let campaign = Campaign::new("logs");
    campaign.mutant(
        "M-001",
        "Expect-Fail: m::timeout m::detected\n\
         Test: core no_such_test\nTest: core detected\nTest: core/sub not_mutated",
        DEFECT,
    );
    let run = campaign.run(&["M-001"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let logs = "verify/target/mutant-worktrees";
    let mut names: Vec<String> = fs::read_dir(campaign.root.join(logs))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".log"))
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "M-001.apply.log",
            "M-001.m.detected.log",
            "M-001.m.timeout.log",
            "M-001.test1.core.log",
            "M-001.test2.core.log",
            "M-001.test3.core_sub.log",
        ]
    );
    let text = |name: &str| fs::read_to_string(campaign.root.join(logs).join(name)).unwrap();
    assert_eq!(text("M-001.m.detected.log"), "m::detected FAILED 1.0s\n");
    assert_eq!(text("M-001.m.timeout.log"), "m::timeout TIMEOUT 1.0s\n");
    assert!(text("M-001.test1.core.log").contains("no_such_test"));
    assert!(text("M-001.test2.core.log").contains("test result: FAILED"));
    let named: Vec<&str> = run
        .stderr
        .lines()
        .filter_map(|line| line.split_once("log kept: "))
        .map(|(_, path)| path.trim_end_matches(')'))
        .collect();
    assert_eq!(
        named,
        [
            "M-001.test1.core.log",
            "M-001.test3.core_sub.log",
            "M-001.m.timeout.log"
        ]
        .map(|name| format!("{logs}/{name}"))
    );
}
