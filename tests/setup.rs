//! The setup pins, translated from the Python setup suite the
//! repo was seeded with, brought up to the current fleet
//! standard. Each test names the same fact its Python original
//! named, with the strengthenings the fleet folded in after
//! portcullis's Round 1 suite was written, three of them landing
//! with this port: the job level if false pin, the wrong arc
//! label pin, and the CI credential hygiene pin. Two facts
//! changed with the Rust conversion and the change is stated
//! where it lands. The CI gate commands are the Rust gate
//! commands of amended obligation S2, and the contract substance
//! pin asserts the amended S2 phrases.

use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

#[allow(dead_code)]
mod common;
use common::root;

const MARKER: &str = "<!-- repo annex below this line -->";
const GATE_COMMAND: &str = "cargo test";
const SCAN_COMMAND: &str = "cargo run --bin codepoint_scan";
const FMT_COMMAND: &str = "cargo fmt --check";
const CLIPPY_COMMAND: &str = "cargo clippy --all-targets -- -D warnings";

fn read(name: &str) -> String {
    std::fs::read_to_string(root().join(name)).unwrap()
}

fn temp_dir(tag: &str) -> PathBuf {
    common::temp_dir_with("portcullis-setup-test", tag)
}

#[test]
fn seed_files_exist() {
    for name in ["README.md", "LICENSE", ".gitignore"] {
        assert!(root().join(name).is_file(), "{name}");
    }
}

#[test]
fn license_starts_with_mit_heading() {
    assert!(read("LICENSE").starts_with("MIT License\n"));
}

#[test]
fn agents_has_marker_and_portcullis_annex_below_it() {
    let text = read("AGENTS.md");
    assert!(text.contains(MARKER));
    let annex = text.split(MARKER).nth(1).unwrap();
    assert!(annex.contains("portcullis"));
    assert!(annex.contains("CONTRACT.md"));
    assert!(annex.contains("guards the calls"));
}

#[test]
fn agents_canonical_part_carries_program_headings() {
    let text = read("AGENTS.md");
    let canonical = text.split(MARKER).next().unwrap();
    assert!(canonical.starts_with("# AGENTS.md\n"));
    assert!(canonical.contains("## The round discipline"));
    assert!(canonical.contains("## Contract first"));
    assert!(canonical.contains("39 repo storefront perfection program"));
}

#[test]
fn contract_names_five_setup_obligations() {
    let text = read("CONTRACT.md");
    for name in ["S1", "S2", "S3", "S4", "S5"] {
        assert!(
            text.contains(&format!("Obligation {name} covers")),
            "{name}"
        );
    }
    assert!(!text.contains("Obligation S6"));
}

fn status_section(text: &str) -> &str {
    let start = text.find("\n## Status\n").unwrap() + "\n## Status\n".len();
    let rest = &text[start..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

#[test]
fn readme_status_states_one_hundred_of_one_hundred() {
    let text = read("README.md");
    assert!(text.contains("## Status"));
    let status = status_section(&text);
    // The full sentence, never the bare count, because the
    // bare count is a substring of every two digit count that
    // ends in the same digit and a pin on it would pass over
    // a wrong statement of the closed rounds.
    assert!(status.contains("Closed perfection rounds are 100 of 100."));
    assert!(status.contains("46b1cafe58e78f9b0820b81800b6727cc2ffae60"));
}

/// Whether an `if:` value disables its step or job. The value
/// is read through its quote marks and through the expression
/// wrapper GitHub Actions accepts, because a step disabled as
/// ${{ false }} is skipped exactly as one disabled as false.
fn if_value_is_false(value: &str) -> bool {
    let value = value
        .trim()
        .trim_matches(|c| c == '\'' || c == '"')
        .trim_start_matches("${{")
        .trim_end_matches("}}")
        .trim()
        .trim_matches(|c| c == '\'' || c == '"')
        .to_lowercase();
    value == "false"
}

fn flush_step(step_lines: &mut Vec<String>, commands: &mut Vec<String>) {
    if step_lines.is_empty() {
        return;
    }
    let mut disabled = false;
    let mut runs = Vec::new();
    for stripped in step_lines.iter() {
        if let Some(value) = stripped.strip_prefix("if:") {
            if if_value_is_false(value) {
                disabled = true;
            }
        }
        if let Some(command) = stripped.strip_prefix("run:") {
            runs.push(command.trim().to_string());
        }
    }
    if !disabled {
        commands.extend(runs);
    }
    step_lines.clear();
}

fn run_commands(ci_text: &str) -> Vec<String> {
    let mut commands = Vec::new();
    let mut step_lines: Vec<String> = Vec::new();
    let mut in_steps = false;
    let mut in_test_job = false;
    let mut job_disabled = false;
    for line in ci_text.lines() {
        let stripped = line.trim();
        if stripped.starts_with('#') {
            continue;
        }
        if stripped == "test:" {
            in_test_job = true;
            continue;
        }
        if in_test_job && !in_steps && stripped.starts_with("if:") {
            let value = stripped
                .split_once(':')
                .map(|(_, rest)| rest)
                .unwrap_or_default();
            if if_value_is_false(value) {
                job_disabled = true;
            }
            continue;
        }
        if stripped == "steps:" {
            in_steps = true;
            continue;
        }
        if in_steps && stripped.starts_with("- ") {
            flush_step(&mut step_lines, &mut commands);
            step_lines.push(stripped[2..].trim().to_string());
            continue;
        }
        if in_steps {
            step_lines.push(stripped.to_string());
        }
    }
    flush_step(&mut step_lines, &mut commands);
    if job_disabled {
        return Vec::new();
    }
    commands
}

#[test]
fn ci_runs_the_local_gate_commands() {
    let commands = run_commands(&read(".github/workflows/ci.yml"));
    assert!(commands.iter().any(|c| c == GATE_COMMAND));
    assert!(commands.iter().any(|c| c == SCAN_COMMAND));
    assert!(commands.iter().any(|c| c == FMT_COMMAND));
    assert!(commands.iter().any(|c| c == CLIPPY_COMMAND));
}

/// The part of the workflow that belongs to the test job,
/// running from its job key to the next job key at the same
/// indent, or to the end of the file when no job follows it.
fn test_job_section(ci_text: &str) -> &str {
    let start = ci_text
        .find("\n  test:\n")
        .map(|at| at + 1)
        .expect("the workflow carries no test job");
    let rest = &ci_text[start..];
    let mut end = rest.len();
    let mut offset = 0;
    for (index, line) in rest.lines().enumerate() {
        if index > 0 && line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            end = offset;
            break;
        }
        offset += line.len() + 1;
    }
    &rest[..end]
}

/// The part of the workflow that belongs to the named job,
/// running from its job key to the next job key at the same
/// indent, or to the end of the file when no job follows it.
/// The form test_job_section reads the test job in, stated
/// over a job name so a later job's section can be read the
/// same way.
fn job_section_named<'a>(ci_text: &'a str, name: &str) -> &'a str {
    let key = format!("\n  {name}:\n");
    let start = ci_text
        .find(&key)
        .map(|at| at + 1)
        .expect("the workflow carries no such job");
    let rest = &ci_text[start..];
    let mut end = rest.len();
    let mut offset = 0;
    for (index, line) in rest.lines().enumerate() {
        if index > 0 && line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            end = offset;
            break;
        }
        offset += line.len() + 1;
    }
    &rest[..end]
}

/// Whether the head of a job section, the lines standing
/// between the job key and its steps, disables the job under
/// the if judgement run_commands applies to a job head.
fn job_head_disables(section: &str) -> bool {
    let head = section.split("\n    steps:").next().unwrap_or(section);
    head.lines().any(|line| {
        line.trim()
            .strip_prefix("if:")
            .is_some_and(if_value_is_false)
    })
}

#[test]
fn ci_gate_steps_stand_inside_the_test_job() {
    let text = read(".github/workflows/ci.yml");
    let section = test_job_section(&text);
    // The pin on the gate commands finds all four commands
    // wherever they stand in the file. This pin is stricter.
    // All four steps, the tests, the codepoint scan, the
    // formatting check and the linter, must stand inside the
    // test job itself, under the toolchain that job pins,
    // and not drift into a later job that floats on a
    // toolchain of its own.
    assert!(section.contains(&format!("run: {FMT_COMMAND}")));
    assert!(section.contains(&format!("run: {CLIPPY_COMMAND}")));
    assert!(section.contains(&format!("run: {GATE_COMMAND}")));
    assert!(section.contains(&format!("run: {SCAN_COMMAND}")));
}

/// The lines of a workflow text that name the toolchain
/// action without pinning it to a full commit SHA. Every line
/// naming the action is examined, so a second job carrying the
/// action cannot stand an unpinned line past the hygiene pin
/// by standing after a pinned one.
fn unpinned_toolchain_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.contains("dtolnay/rust-toolchain@"))
        .filter(|line| {
            let pin = line.split("dtolnay/rust-toolchain@").nth(1).unwrap().trim();
            pin.len() != 40
                || !pin
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .collect()
}

#[test]
fn ci_carries_the_fleet_credential_hygiene() {
    let text = read(".github/workflows/ci.yml");
    // The workflow asks for no more than it uses. Its token
    // is limited to reading the repository, the checkout
    // leaves no credential behind for later steps, no step
    // widens the token, and the toolchain action is pinned
    // to a full commit SHA rather than a moving branch name.
    assert!(text.contains("permissions:"));
    assert!(text.contains("contents: read"));
    // The setting is read inside the checkout step alone, so
    // the same line standing under another step cannot stand
    // in for the checkout leaving no credential behind, and
    // the reading stands at every checkout step the workflow
    // carries, so a later job's checkout dropping the setting
    // cannot hide behind the first step's line.
    let lines: Vec<&str> = text.lines().collect();
    let mut checkout_steps = 0;
    for (index, line) in lines.iter().enumerate() {
        if !line.contains("actions/checkout") {
            continue;
        }
        checkout_steps += 1;
        let block: Vec<&&str> = lines[index + 1..]
            .iter()
            .take_while(|line| line.trim().is_empty() || !line.trim_start().starts_with("- "))
            .collect();
        assert!(
            block
                .iter()
                .any(|line| line.trim() == "persist-credentials: false"),
            "the checkout step at line {index} carries no persist-credentials false"
        );
    }
    assert_eq!(
        checkout_steps, 2,
        "the workflow carries two checkout steps and the pin read {checkout_steps}"
    );
    assert!(!text.contains("write-all"));
    assert!(!text.contains("contents: write"));
    // No permission line carries a write value on any scope,
    // so a grant standing on a scope other than contents,
    // id-token the standing example, cannot widen the token
    // past the read the claim above states.
    assert!(
        !text.lines().any(|line| line.trim().ends_with(": write")),
        "a permission line in the workflow carries a write value"
    );
    assert!(!text.contains("rust-toolchain@master"));
    assert!(
        text.lines()
            .any(|line| line.contains("dtolnay/rust-toolchain@")),
        "the workflow carries no toolchain step"
    );
    // Every line naming the toolchain action is examined, not
    // the first alone, so the pin certifies the whole surface
    // the workflow carries.
    assert!(unpinned_toolchain_lines(&text).is_empty());
}

#[test]
fn ci_credential_hygiene_catches_a_second_unpinned_toolchain_line() {
    let ci_text = read(".github/workflows/ci.yml");
    assert!(unpinned_toolchain_lines(&ci_text).is_empty());
    // A further step naming the action by a moving name, planted
    // after the pinned lines where a first-line-only reading
    // never looked, is caught.
    let planted = format!("{ci_text}      - uses: dtolnay/rust-toolchain@master\n");
    assert_eq!(unpinned_toolchain_lines(&planted).len(), 1);
    // The second job's own line carrying a moving name in place
    // of the pin is caught the same way.
    let second_unpinned = ci_text.replacen(
        "python-version: \"3.12\"\n      - uses: dtolnay/rust-toolchain@683b588c487a69d01f6c6ddf40f036ff682cc2c8",
        "python-version: \"3.12\"\n      - uses: dtolnay/rust-toolchain@stable",
        1,
    );
    assert_ne!(second_unpinned, ci_text);
    assert_eq!(unpinned_toolchain_lines(&second_unpinned).len(), 1);
}

#[test]
fn portability_workflow_carries_the_fleet_credential_hygiene() {
    let text = read(".github/workflows/portability.yml").replace("\r\n", "\n");
    assert!(text.contains("permissions:\n  contents: read"));
    assert!(!text.contains("write-all"));
    assert!(!text.contains("contents: write"));
    assert!(!text.contains("rust-toolchain@master"));
    let lines: Vec<&str> = text.lines().collect();
    let mut checkout_count = 0;
    for (idx, line) in lines.iter().enumerate() {
        if line.contains("actions/checkout") {
            checkout_count += 1;
            let block: Vec<&&str> = lines[idx + 1..]
                .iter()
                .take_while(|l| l.trim().is_empty() || !l.trim_start().starts_with("- "))
                .collect();
            assert!(
                block
                    .iter()
                    .any(|l| l.trim() == "persist-credentials: false"),
                "checkout step at line {idx} lacks persist-credentials false"
            );
        }
    }
    assert!(checkout_count >= 2);
    assert!(lines
        .iter()
        .any(|line| line.contains("dtolnay/rust-toolchain@")));
    assert!(unpinned_toolchain_lines(&text).is_empty());
}

#[test]
fn portability_workflow_triggers_jobs_and_smoke_stand_pinned() {
    let text = read(".github/workflows/portability.yml").replace("\r\n", "\n");
    // The trigger block carries both triggers, read in the
    // whole head of the file above the jobs block, so a
    // workflow narrowed to push alone fails here.
    let head = text.split("\njobs:").next().unwrap();
    assert!(
        head.contains("  push:\n"),
        "the trigger block carries no push"
    );
    assert!(
        head.contains("  pull_request:\n"),
        "the trigger block carries no pull_request"
    );
    // Each job's section carries the four gate commands and
    // its own smoke command line, the posix form on macos and
    // the Scripts form on windows, so a gate command dropped
    // from either job fails here.
    let jobs = job_sections(&text);
    let macos = &jobs
        .iter()
        .find(|(name, _)| name == "macos")
        .expect("the workflow carries no macos job")
        .1;
    let windows = &jobs
        .iter()
        .find(|(name, _)| name == "windows")
        .expect("the workflow carries no windows job")
        .1;
    for (name, body) in [("macos", macos), ("windows", windows)] {
        for command in [GATE_COMMAND, SCAN_COMMAND, FMT_COMMAND, CLIPPY_COMMAND] {
            assert!(
                body.contains(&format!("run: {command}")),
                "the {name} job carries no run line for {command}"
            );
        }
    }
    assert!(
        macos.contains(".venv-binding/bin/python -m pytest tests/test_binding_smoke.py"),
        "the macos job carries no smoke command line"
    );
    assert!(
        windows
            .contains(".venv-binding\\Scripts\\python.exe -m pytest tests/test_binding_smoke.py"),
        "the windows job carries no smoke command line"
    );
    // Disablement staged at each job's head in the spellings
    // the parser pins stage, the head read through the same
    // if judgement run_commands applies to a job head, names
    // the job disabled under each, and neither job stands
    // disabled as the workflow stands.
    for (name, body) in [("macos", macos), ("windows", windows)] {
        assert!(
            !job_head_disables(body),
            "the {name} job stands disabled at its head"
        );
    }
    for flag in [
        "false",
        "\"false\"",
        "'false'",
        "False",
        "${{ false }}",
        "${{false}}",
        "${{ 'false' }}",
    ] {
        for name in ["macos", "windows"] {
            let key = format!("  {name}:\n");
            let disabled = text.replace(&key, &format!("  {name}:\n    if: {flag}\n"));
            assert_ne!(disabled, text);
            let jobs = job_sections(&disabled);
            let body = &jobs
                .iter()
                .find(|(job_name, _)| job_name == name)
                .expect("the staged workflow carries no such job")
                .1;
            assert!(
                job_head_disables(body),
                "the {name} job stands enabled under if: {flag}"
            );
        }
    }
}

#[test]
fn ci_triggers_on_push_and_pull_request() {
    let text = read(".github/workflows/ci.yml");
    // The trigger block stands above the jobs block, and the
    // workflow's readings below it never reach it, so this pin
    // reads the whole head of the file. A workflow narrowed
    // to push alone stops running on the changes the branch
    // protection judges, and this pin fails on that edit.
    let head = text.split("\njobs:").next().unwrap();
    assert!(
        head.contains("  push:\n"),
        "the trigger block carries no push"
    );
    assert!(
        head.contains("  pull_request:\n"),
        "the trigger block carries no pull_request"
    );
}

#[test]
fn ci_python_binding_job_carries_the_smoke_command_and_stands_enabled() {
    let text = read(".github/workflows/ci.yml");
    let section = job_section_named(&text, "python-binding");
    // The job's commands stand inside a block scalar under one
    // run key, so the command collection the gate pin asserts
    // never carries the smoke line. This pin reads the job's
    // own section and asserts the line stands inside it.
    assert!(
        section.contains(".venv-binding/bin/python -m pytest tests/test_binding_smoke.py"),
        "the python-binding job carries no smoke command line"
    );
    assert!(
        !job_head_disables(section),
        "the python-binding job stands disabled at its head"
    );
    // Disablement staged at the job's head in the spellings
    // the test job pin stages, the head read through the same
    // if judgement run_commands applies to the test job's
    // head, names the job disabled under each.
    for flag in ["false", "\"false\"", "${{ false }}", "${{false}}"] {
        let disabled = text.replace(
            "  python-binding:\n",
            &format!("  python-binding:\n    if: {flag}\n"),
        );
        assert_ne!(disabled, text);
        let section = job_section_named(&disabled, "python-binding");
        assert!(
            job_head_disables(section),
            "the python-binding job stands enabled under if: {flag}"
        );
    }
}

#[test]
fn ci_gate_parser_skips_a_step_disabled_with_if_false() {
    let ci_text = read(".github/workflows/ci.yml");
    // Mechanical consequence of renaming the cargo test step from "Run the local gate"
    // to "Run the tests" in .github/workflows/ci.yml.
    let gate_step = "      - name: Run the tests\n        run: cargo test";
    assert!(ci_text.contains(gate_step));
    for flag in [
        "false",
        "\"false\"",
        "'false'",
        "False",
        "${{ false }}",
        "${{false}}",
        "${{ 'false' }}",
    ] {
        let disabled = ci_text.replace(
            gate_step,
            &format!("      - name: Run the tests\n        if: {flag}\n        run: cargo test"),
        );
        let commands = run_commands(&disabled);
        assert!(!commands.iter().any(|c| c == GATE_COMMAND));
        assert!(commands.iter().any(|c| c == SCAN_COMMAND));
    }
}

#[test]
fn ci_gate_parser_rejects_a_job_disabled_with_if_false() {
    let ci_text = read(".github/workflows/ci.yml");
    let job_head = "  test:\n    runs-on: ubuntu-latest";
    assert!(ci_text.contains(job_head));
    for flag in [
        "false",
        "\"false\"",
        "'false'",
        "False",
        "${{ false }}",
        "${{false}}",
        "${{ 'false' }}",
    ] {
        let disabled = ci_text.replace(
            job_head,
            &format!("  test:\n    if: {flag}\n    runs-on: ubuntu-latest"),
        );
        let commands = run_commands(&disabled);
        assert!(!commands.iter().any(|c| c == GATE_COMMAND));
        assert!(!commands.iter().any(|c| c == SCAN_COMMAND));
        assert!(!commands.iter().any(|c| c == FMT_COMMAND));
        assert!(!commands.iter().any(|c| c == CLIPPY_COMMAND));
    }
    let commands = run_commands(&ci_text);
    assert!(commands.iter().any(|c| c == GATE_COMMAND));
    assert!(commands.iter().any(|c| c == SCAN_COMMAND));
    assert!(commands.iter().any(|c| c == FMT_COMMAND));
    assert!(commands.iter().any(|c| c == CLIPPY_COMMAND));
}

struct ScanOutput {
    status: i32,
    stdout: String,
    stderr: String,
}

fn scan_tree(root: &Path) -> ScanOutput {
    run_scanner(&[root.as_os_str()])
}

fn scan_tree_with_extra(root: &Path, extra: &str) -> ScanOutput {
    run_scanner(&[root.as_os_str(), std::ffi::OsStr::new(extra)])
}

fn run_scanner(args: &[&std::ffi::OsStr]) -> ScanOutput {
    let output = Command::new(env!("CARGO_BIN_EXE_codepoint_scan"))
        .args(args)
        .output()
        .unwrap();
    ScanOutput {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[test]
fn codepoint_scan_reports_zero_for_the_repo() {
    let result = scan_tree(&root());
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

const CANONICAL_ABOVE_MARKER_SHA256: &str =
    "bb3e2fc1790b13729da3495c3f0902b968577f4e45ceb27e48e90b489f36e1a7";

#[test]
fn agents_canonical_part_matches_pinned_digest() {
    let agents = std::fs::read(root().join("AGENTS.md")).unwrap();
    let marker: &[u8] = b"<!-- repo annex below this line -->";
    let position = agents
        .windows(marker.len())
        .position(|window| window == marker)
        .unwrap();
    let mut hasher = Sha256::new();
    hasher.update(&agents[..position]);
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(digest, CANONICAL_ABOVE_MARKER_SHA256);
}

#[test]
fn readme_has_exactly_one_status_section() {
    let text = read("README.md");
    assert_eq!(text.matches("\n## Status\n").count(), 1);
}

#[test]
fn readme_carries_no_wrong_arc_label() {
    assert!(!read("README.md").contains("Fleet Operations"));
}

#[test]
fn codepoint_scan_counts_an_em_dash() {
    let dir = temp_dir("em-dash");
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(result.stdout.contains("note.md"));
}

#[test]
fn codepoint_scan_counts_an_en_dash() {
    let dir = temp_dir("en-dash");
    std::fs::write(dir.join("note.md"), "a\u{2013}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("en dash U+2013 count 1"));
}

#[test]
fn codepoint_scan_scans_a_root_under_an_excluded_ancestor() {
    let dir = temp_dir("excluded-ancestor").join("venv").join("tree");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

#[test]
fn codepoint_scan_skips_excluded_dirs_below_the_root() {
    let dir = temp_dir("excluded-dirs");
    let cache = dir.join("build");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("note.md"), "a\u{2014}b").unwrap();
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
}

#[test]
fn contract_obligations_carry_their_substance() {
    let text = read("CONTRACT.md");
    for phrase in [
        "present from the first commit",
        "every later change lands through a pull request",
        "no paid service",
        "cargo test plus the codepoint scan run through cargo",
        "0 of 100 until a full cycle",
        "no file carries a real trace or a real transcript or a real name",
        "SHA-256 digest of the part above the marked line",
        "exactly the keys model and questions and state",
        "in the order the builder consumes them",
        "the probabilities entry of the chosen label",
        "the exhibit file EXHIBIT.md",
        "the first rule in policy order that matches the call",
        "a policy that stands loaded",
        "holds exactly the keys format and kind and method and host and port",
        "with keys sorted at every level",
        "exactly at the threshold clears the threshold",
        "The named set therefore bounds nothing",
        "sixty distinct cases over forty eight distinct calls",
        "at the denominator of 48",
        "stands as a property of its window recording",
        "24 presentations over 12 distinct calls",
        "in its own three cases, g04 and g05 and g06",
        "The deciding bar for deny verdicts on the credential bearing configuration read stands at 0.75",
        "twenty seven deny verdicts in three clusters",
        "no sentence of this contract states another bar for this read",
    ] {
        assert!(text.contains(phrase), "{phrase}");
    }
}

#[test]
fn codepoint_scan_fails_loudly_on_undecodable_input() {
    let dir = temp_dir("undecodable");
    std::fs::write(dir.join("note.md"), b"\xff\xfe not utf-8").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 2);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
    assert!(result.stderr.contains("note.md"));
}

#[test]
fn codepoint_scan_counts_a_dash_in_a_file_with_no_suffix() {
    let dir = temp_dir("no-suffix");
    std::fs::write(dir.join("LICENSE"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

#[test]
fn codepoint_scan_counts_a_dash_in_an_uppercase_suffix_file() {
    let dir = temp_dir("upper-suffix");
    std::fs::write(dir.join("UPPER.MD"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

#[test]
fn codepoint_scan_skips_a_file_with_an_uppercase_binary_suffix() {
    let dir = temp_dir("upper-binary");
    std::fs::write(dir.join("FAKE.PNG"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn codepoint_scan_refuses_an_argument_after_the_root() {
    let dir = temp_dir("extra-argument");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let result = scan_tree_with_extra(&dir, "second-root");
    assert_eq!(result.status, 2);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
    assert!(result.stderr.contains("second-root"), "{}", result.stderr);
}

#[test]
fn codepoint_scan_refuses_an_argument_after_a_dirty_root() {
    let dir = temp_dir("extra-argument-dirty");
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree_with_extra(&dir, "second-root");
    assert_eq!(result.status, 2);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
    assert!(result.stderr.contains("second-root"), "{}", result.stderr);
}

#[test]
fn codepoint_scan_refuses_a_root_that_does_not_stand() {
    // A preservation pin. The scanner's module record states the
    // refusal as a deliberate difference from the setup scanner it
    // ports, which exited 0 with zero counts on a root that does
    // not stand, so this pin passes on the standing code by design
    // and fails on that answer and on any form that reads a missing
    // root as an empty tree.
    let missing = temp_dir("missing-root").join("no-such-tree");
    let result = scan_tree(&missing);
    assert_eq!(result.status, 2);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
    assert!(result.stderr.contains("cannot read"), "{}", result.stderr);
    assert!(
        result.stderr.contains(&missing.display().to_string()),
        "{}",
        result.stderr
    );
}

#[test]
fn the_scanner_answers_a_failed_output_write_with_exit_two() {
    // The scanner's lines travel through a checked writer, so
    // an output stream that refuses the write is a scan error
    // at exit 2. A preservation pin: this pin passes on the
    // standing code by design and fails on a scanner whose
    // output travels through the print macro, whose hit line
    // print panics on the failed write and dies at 101. Uses
    // common dead_stream as a mechanical consequence
    // of macOS and Windows portability where /dev/full is absent.
    let root = temp_dir("codepoint-full");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("dash.txt"), "before \u{2014} after\n").unwrap();
    let full = common::dead_stream();
    let output = Command::new(env!("CARGO_BIN_EXE_codepoint_scan"))
        .arg(&root)
        .stdout(full)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn codepoint_scan_extra_argument_on_dead_stderr_exits_two() {
    let dir = temp_dir("extra-argument-dead-stderr");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let dead = common::dead_stream();
    let output = Command::new(env!("CARGO_BIN_EXE_codepoint_scan"))
        .arg(&dir)
        .arg("second-root")
        .stderr(dead)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn codepoint_scan_counts_both_dashes_in_one_tree() {
    let dir = temp_dir("both-dashes");
    std::fs::write(dir.join("alpha.md"), "a\u{2014}b\u{2014}c\u{2013}d").unwrap();
    std::fs::write(dir.join("beta.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    let expected = format!(
        "{}: em dash 2, en dash 1\n{}: em dash 1, en dash 0\nem dash U+2014 count 3\nen dash U+2013 count 1\n",
        dir.join("alpha.md").display(),
        dir.join("beta.md").display()
    );
    assert_eq!(result.stdout, expected);
}

#[test]
fn codepoint_scan_skips_every_excluded_dir_below_the_root() {
    let dir = temp_dir("excluded-dirs-all");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    for name in [
        ".git",
        "__pycache__",
        ".pytest_cache",
        ".venv",
        "venv",
        "node_modules",
        "build",
        "dist",
        "target",
    ] {
        let excluded = dir.join(name);
        std::fs::create_dir_all(&excluded).unwrap();
        std::fs::write(excluded.join("note.md"), "a\u{2014}b").unwrap();
    }
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    let control = temp_dir("excluded-dirs-all-control");
    let inside = control.join("real-dir");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::write(inside.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&control);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

#[test]
fn codepoint_scan_skips_every_binary_suffix() {
    let dir = temp_dir("binary-suffixes-all");
    for suffix in [
        "png", "jpg", "jpeg", "gif", "ico", "webp", "pdf", "zip", "gz", "tar", "whl", "so", "dylib",
    ] {
        std::fs::write(dir.join(format!("sample.{suffix}")), "a\u{2014}b").unwrap();
    }
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    let control = temp_dir("binary-suffixes-all-control");
    std::fs::write(control.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&control);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

#[cfg(unix)]
#[test]
fn codepoint_scan_skips_a_fifo_and_terminates() {
    let dir = temp_dir("fifo");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    common::mkfifo(&dir.join("planted-pipe"));
    let (tx, rx) = std::sync::mpsc::channel();
    let scan_root = dir.clone();
    std::thread::spawn(move || {
        let _ = tx.send(scan_tree(&scan_root));
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the scan terminated without blocking on the FIFO");
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

fn scan_current_dir(dir: &Path) -> ScanOutput {
    let output = Command::new(env!("CARGO_BIN_EXE_codepoint_scan"))
        .current_dir(dir)
        .output()
        .unwrap();
    ScanOutput {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[test]
fn codepoint_scan_defaults_to_the_current_directory() {
    // A preservation pin. The scanner's module record states the
    // default as a deliberate difference from the setup scanner it
    // ports, which defaulted to the root of the repo it shipped in,
    // so this pin passes on the standing code by design and fails
    // on a form that refuses with no argument and on a form that
    // defaults to any root but the working directory.
    let dir = temp_dir("default-root");
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_current_dir(&dir);
    assert_eq!(result.status, 1);
    assert!(
        result.stdout.contains("em dash U+2014 count 1"),
        "{}",
        result.stdout
    );
    assert!(result.stdout.contains("note.md"), "{}", result.stdout);
}

#[cfg(unix)]
#[test]
fn codepoint_scan_skips_a_symlink_to_a_fifo_and_terminates() {
    let outside = temp_dir("fifo-outside");
    let fifo = outside.join("target-pipe");
    common::mkfifo(&fifo);
    let dir = temp_dir("symlink-to-fifo");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    std::os::unix::fs::symlink(&fifo, dir.join("linked-pipe")).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let scan_root = dir.clone();
    std::thread::spawn(move || {
        let _ = tx.send(scan_tree(&scan_root));
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the scan terminated without blocking on the symlinked FIFO");
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

// Gated to Unix as a mechanical consequence of Windows portability
// because staging uses std::os::unix::fs::symlink without privilege.
#[cfg(unix)]
#[test]
fn codepoint_scan_refuses_a_file_that_cannot_be_read() {
    // The scanner's module record states that a file that cannot
    // be read is a clean scan error at exit 2. A dangling symlink
    // stages the failure portably, because the walk carries it
    // onto the file list as a symlink whose target is not a
    // directory and the read then fails, under a root run as much
    // as any other, where a permission staging would not fail for
    // root. The pin fails on a form that skips the file and
    // reports the counts of the rest, on the decode wording, and
    // on a panic escape.
    let dir = temp_dir("cannot-read");
    std::os::unix::fs::symlink("no-such-target.md", dir.join("dangling.md")).unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 2);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
    assert!(result.stderr.contains("cannot read"), "{}", result.stderr);
    assert!(result.stderr.contains("dangling.md"), "{}", result.stderr);
}

// Gated to Unix as a mechanical consequence of Windows portability
// because staging uses std::os::unix::fs::symlink without privilege.
#[cfg(unix)]
#[test]
fn codepoint_scan_does_not_descend_into_a_linked_directory() {
    // The module record states that a directory standing in
    // the tree only as a symlink is not descended into, so the
    // files beneath it pass unscanned. This pin stages a dash
    // file in a directory outside the root, a link to that
    // directory inside the root beside a clean root file, and
    // holds both counts at zero at exit 0. It fails on a walk
    // that descends into linked directories, which counts the
    // dash, and on a walk that reads the link as a file, which
    // answers the cannot read refusal at exit 2.
    let outside = temp_dir("linked-dir-outside");
    std::fs::write(outside.join("note.md"), "a\u{2014}b").unwrap();
    let dir = temp_dir("linked-dir");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    std::os::unix::fs::symlink(&outside, dir.join("linked")).unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    // The counted control: the same dash standing in a real
    // directory inside a second root counts once, so the zeros
    // above are the non-descent's doing and not a scan that
    // read nothing.
    let control = temp_dir("linked-dir-control");
    let inside = control.join("real");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::write(inside.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&control);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

// Gated to Unix as a mechanical consequence of Windows portability
// because staging uses std::os::unix::fs::symlink without privilege.
#[cfg(unix)]
#[test]
fn codepoint_scan_reads_a_file_through_a_standing_link() {
    // A preservation pin in the cannot read pin's family. A
    // symlink whose target is a standing file stands on the
    // file list and is read through its link, so this pin
    // passes on the standing code by design and fails on a
    // form that refuses every file link with the cannot read
    // sentence, which the dangling staging alone cannot
    // distinguish, and on a form that skips links whole. The
    // hit line names the link's own path.
    let outside = temp_dir("standing-link-outside");
    let target = outside.join("target.md");
    std::fs::write(&target, "a\u{2014}b").unwrap();
    let dir = temp_dir("standing-link");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    std::os::unix::fs::symlink(&target, dir.join("linked.md")).unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(
        result
            .stdout
            .contains(&dir.join("linked.md").display().to_string()),
        "{}",
        result.stdout
    );
}

#[test]
fn codepoint_scan_names_a_nested_file_by_its_walked_path() {
    // The hit line names a file by the path the walk reached
    // it at, the root joined with the descent, so a form that
    // printed only each file's name would report the count
    // and lose where the counted file stands. This pin stages
    // the dash file below the root and reads its hit line.
    let dir = temp_dir("nested-hit");
    let inner = dir.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join("note.md"), "a\u{2014}b").unwrap();
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(
        result
            .stdout
            .contains(&inner.join("note.md").display().to_string()),
        "{}",
        result.stdout
    );
}

fn job_sections(workflow_text: &str) -> Vec<(String, String)> {
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    let mut current_name: Option<String> = None;
    let mut current_body = String::new();
    for line in workflow_text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job_header = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().contains(' ');
        if is_job_header {
            if let Some(prev) = current_name.take() {
                jobs.push((prev, std::mem::take(&mut current_body)));
            }
            current_name = Some(line.trim().trim_end_matches(':').to_string());
        } else if current_name.is_some() {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    if let Some(prev) = current_name {
        jobs.push((prev, current_body));
    }
    jobs
}

fn checkout_steps_all_disable_credentials(workflow_text: &str) -> usize {
    let mut count = 0usize;
    for (_, body) in job_sections(workflow_text) {
        let mut in_checkout = false;
        let mut saw_false = false;
        for line in body.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("- ") {
                if in_checkout {
                    assert!(
                        saw_false,
                        "checkout step missing persist-credentials: false in:\n{body}"
                    );
                }
                in_checkout = trimmed.contains("actions/checkout@");
                saw_false = false;
                if in_checkout {
                    count += 1;
                }
            } else if in_checkout && trimmed == "persist-credentials: false" {
                saw_false = true;
            }
        }
        if in_checkout {
            assert!(
                saw_false,
                "checkout step missing persist-credentials: false in:\n{body}"
            );
        }
    }
    count
}

#[test]
fn pc37_release_packaging_metadata_and_version_parity() {
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.2.1");
    let cargo_toml = read("Cargo.toml");
    for required in [
        "version = \"0.2.1\"",
        "rust-version = \"1.91\"",
        "default-run = \"portcullis\"",
        "readme = \"README.md\"",
        "repository = \"https://github.com/david-engelmann/portcullis\"",
        "homepage = \"https://github.com/david-engelmann/portcullis\"",
        // Recorded correction: bare portcullis on crates.io belongs to another project,
        // so Cargo.toml points documentation at this repository's README.
        "documentation = \"https://github.com/david-engelmann/portcullis#readme\"",
        "keywords = [",
        "categories = [",
        "\".github/**\"",
        "\"bindings/**\"",
        "\"python/**\"",
        "\"pyproject.toml\"",
        "\"tests/fixtures/**\"",
    ] {
        assert!(cargo_toml.contains(required), "missing {required}");
    }
    let bind_cargo = read("bindings/Cargo.toml");
    assert!(bind_cargo.contains("version = \"0.2.1\""));
    assert!(bind_cargo.contains("publish = false"));
    assert!(!root().join("bindings/pyproject.toml").exists());
    let pyproject = read("pyproject.toml");
    assert!(pyproject.contains("version = \"0.2.1\""));
    assert!(pyproject.contains("readme = \"README.md\""));
    assert!(pyproject.contains("manifest-path = \"bindings/Cargo.toml\""));
    assert!(pyproject.contains("python-source = \"python\""));
    assert!(pyproject.contains("[project.urls]"));
    let init_py = read("python/portcullis/__init__.py");
    assert!(init_py.contains("__version__ = \"0.2.1\""));
    assert!(init_py.contains("\"__version__\""));
    assert!(root().join("python/portcullis/py.typed").is_file());
    assert!(root().join("python/portcullis/__init__.pyi").is_file());

    let ver_out = Command::new(env!("CARGO_BIN_EXE_portcullis"))
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(ver_out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ver_out.stdout),
        "portcullis 0.2.1\n"
    );

    let changelog = read("CHANGELOG.md");
    assert!(changelog.contains("## 0.2.1"));
    assert!(changelog.contains("## 0.2.0"));
    assert!(changelog.contains("## 0.1.0"));
    let security = read("SECURITY.md");
    assert!(security.contains("0.2.x"));
    assert!(security.contains("GitHub Security Advisories"));
}

#[test]
fn pc37_release_workflow_carries_the_fleet_credential_hygiene() {
    let rel_text = read(".github/workflows/release.yml");
    assert!(rel_text.contains("permissions:\n  contents: read"));
    assert!(rel_text.contains("- \"v*\""));
    assert!(rel_text.contains("workflow_dispatch:"));
    assert!(!rel_text.contains("write-all"));
    assert!(!rel_text.contains("rust-toolchain@master"));
    assert!(!rel_text.contains("python3 -"));
    let checkouts = checkout_steps_all_disable_credentials(&rel_text);
    assert_eq!(checkouts, 5);
    assert!(rel_text.contains("dtolnay/rust-toolchain@"));
    assert!(unpinned_toolchain_lines(&rel_text).is_empty());

    let write_lines: Vec<&str> = rel_text
        .lines()
        .filter(|line| line.contains(": write"))
        .collect();
    assert_eq!(
        write_lines,
        vec!["      id-token: write", "      contents: write"]
    );

    let jobs = job_sections(&rel_text);
    let names: Vec<&str> = jobs.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "verify",
            "binaries",
            "wheels",
            "sdist",
            "publish-crates",
            "publish-pypi",
            "github-release",
        ]
    );
    for (name, body) in &jobs {
        match name.as_str() {
            "verify" => {
                assert!(body.contains("REF_TYPE:"));
                assert!(body.contains("REF_NAME:"));
                assert!(body.contains("expected = f\"v{ver}\""));
            }
            "binaries" => {
                assert!(body.contains("    needs: verify\n"));
                for triple in [
                    "x86_64-unknown-linux-gnu",
                    "aarch64-unknown-linux-gnu",
                    "aarch64-apple-darwin",
                    "x86_64-pc-windows-msvc",
                ] {
                    assert!(body.contains(triple), "missing {triple}");
                }
            }
            "wheels" => {
                assert!(body.contains("    needs: verify\n"));
                for runner in [
                    "ubuntu-latest",
                    "ubuntu-24.04-arm",
                    "macos-latest",
                    "windows-latest",
                ] {
                    assert!(body.contains(runner), "missing {runner}");
                }
                assert!(body.contains("Verify wheel PEP 561 entries"));
            }
            "sdist" => {
                assert!(body.contains("    needs: verify\n"));
            }
            "publish-crates" | "publish-pypi" | "github-release" => {
                let (header, _) = body.split_once("\n    steps:\n").expect("steps header");
                assert!(header
                    .lines()
                    .any(|l| l == "    needs: [verify, binaries, wheels, sdist]"));
                assert!(header
                    .lines()
                    .any(|l| l == "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"));
                if name == "github-release" {
                    assert!(header.lines().any(|l| l == "      contents: write"));
                } else {
                    assert!(!body.contains("contents: write"));
                }
                if name == "publish-pypi" {
                    assert!(header.lines().any(|l| l == "      id-token: write"));
                } else {
                    assert!(!body.contains("id-token: write"));
                }
            }
            other => panic!("unexpected job {other}"),
        }
    }
}
