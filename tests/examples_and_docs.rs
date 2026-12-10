//! Integration pins for obligations PC-38 and PC-39 covering docs/GUIDE.md,
//! SVG hero and architecture assets, CONTRIBUTING.md, GitHub issue forms,
//! bindings rustdoc collision prevention, examples/policies/coding_agent_policy.json,
//! verified README.md installation commands, examples/quickstart.rs, and examples/agent_gate.py.

#[path = "../examples/quickstart.rs"]
mod quickstart;

use std::path::Path;
use std::process::Command;

// Mechanical consequence of obligation PC-40 renaming crate to ironpost.
use ironpost::{evaluate, load_policy, strict_parse, Value};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn find_python() -> &'static str {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .args(["-c", "import sys"])
            .status()
            .is_ok_and(|status| status.success())
        {
            return candidate;
        }
    }
    panic!("neither python3 nor python is runnable on PATH");
}

fn strip_markdown_link_targets(line: &str) -> String {
    let mut current = line.to_string();
    loop {
        let mut out = String::with_capacity(current.len());
        let bytes = current.as_bytes();
        let mut i = 0;
        let mut changed = false;
        while i < bytes.len() {
            let bang = bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[';
            let open = if bang { i + 1 } else { i };
            if bytes[open] == b'[' {
                if let Some(rel_close) = current[open + 1..].find(']') {
                    let close = open + 1 + rel_close;
                    let label = &current[open + 1..close];
                    if !label.contains('[')
                        && !label.contains(']')
                        && close + 1 < bytes.len()
                        && bytes[close + 1] == b'('
                    {
                        if let Some(rel_end) = current[close + 2..].find(')') {
                            out.push_str(label);
                            i = close + 2 + rel_end + 1;
                            changed = true;
                            continue;
                        }
                    }
                }
            }
            let ch = current[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
        if !changed {
            return out;
        }
        current = out;
    }
}

fn strip_inline_code_spans(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn is_table_delimiter_row(trimmed: &str) -> bool {
    let inner = trimmed.trim_matches('|').trim();
    !inner.is_empty()
        && inner.split('|').all(|cell| {
            let c = cell.trim();
            c.contains('-') && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ' | '\t'))
        })
}

fn strip_html_tags(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    let bytes = line.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<'
            && i + 1 < bytes.len()
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'/')
        {
            if let Some(rel_end) = line[i + 1..].find('>') {
                i = i + 1 + rel_end + 1;
                continue;
            }
        }
        let ch = line[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn check_prose_violations(text: &str) -> Vec<String> {
    let mut violations = Vec::new();
    if text.contains('\u{2014}') {
        violations.push("em dash U+2014".to_string());
    }
    if text.contains('\u{2013}') {
        violations.push("en dash U+2013".to_string());
    }
    let mut in_fence = false;
    let mut fence_marker = String::new();
    for (idx, raw) in text.lines().enumerate() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap();
            let count = trimmed.chars().take_while(|c| *c == ch).count();
            let marker: String = std::iter::repeat_n(ch, count).collect();
            if !in_fence {
                in_fence = true;
                fence_marker = marker;
            } else if trimmed.starts_with(&fence_marker) {
                in_fence = false;
            }
            continue;
        }
        if in_fence || trimmed.starts_with("<!--") {
            continue;
        }
        let no_html = strip_html_tags(raw);
        let cleaned = if trimmed.starts_with('|') {
            if is_table_delimiter_row(trimmed) {
                continue;
            }
            strip_markdown_link_targets(&strip_inline_code_spans(&no_html))
        } else {
            strip_markdown_link_targets(&no_html)
        };
        if cleaned.contains(':') {
            violations.push(format!("line {}: colon in prose: {raw}", idx + 1));
        }
        if cleaned.contains(';') {
            violations.push(format!("line {}: semicolon in prose: {raw}", idx + 1));
        }
    }
    violations
}

fn assert_clean_prose(path: &Path, text: &str) {
    let violations = check_prose_violations(text);
    assert!(
        violations.is_empty(),
        "{} failed prose check: {violations:?}",
        path.display()
    );
}

fn assert_sanitized(path: &Path, text: &str) {
    for forbidden in ["/Users/", "/home/david", "@gmail.com"] {
        assert!(
            !text.contains(forbidden),
            "{} contains unsanitized marker {forbidden:?}",
            path.display()
        );
    }
}

#[test]
fn prose_scanner_rejects_colons_semicolons_and_table_prose_punctuation() {
    assert!(!check_prose_violations("a\u{2014}b").is_empty());
    assert!(!check_prose_violations("a\u{2013}b").is_empty());
    assert!(!check_prose_violations("Plain sentence: bad.").is_empty());
    assert!(!check_prose_violations("Plain sentence; bad.").is_empty());
    assert!(!check_prose_violations("| col | cell: bad |\n").is_empty());
    assert!(!check_prose_violations("| col | cell; bad |\n").is_empty());
    assert!(!check_prose_violations("Keep x < y: bad prose.\n").is_empty());
    assert!(
        check_prose_violations(
            "Clean <picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"a.svg\"><img alt=\"logo\" src=\"a.svg\"></picture> [guide](https://example.test/a:b).\n| col | desc |\n| --- | :---: |\n| `a:b` | clean cell |\n"
        )
        .is_empty()
    );
}

#[test]
fn starter_coding_agent_policy_parses_strictly_and_enforces_boundaries() {
    let policy_path = repo_root().join("examples/policies/coding_agent_policy.json");
    let raw = std::fs::read_to_string(&policy_path).expect("starter policy exists");
    assert_sanitized(&policy_path, &raw);
    let doc = strict_parse(&raw).expect("starter policy strictly parses");
    let policy = load_policy(&doc).expect("starter policy loads cleanly");

    assert_eq!(policy.default, "deny");
    let judgment = policy.judgment.as_ref().expect("judgment block present");
    assert_eq!(judgment.model, "jev-1.14.0");
    assert_eq!(judgment.threshold, 0.75);
    assert_eq!(judgment.escalation, "queue");

    let at = "2031-05-04T12:00:00+00:00";

    // Every staging asserts the decision's source whole beside
    // the decision word, so the deletion or narrowing of any
    // rule the stagings reach answers here even where the
    // decision word would still come from the deny default.
    let rule_source = |id: &str| -> Value {
        Value::obj(vec![
            ("type", Value::text("rule")),
            ("rule", Value::text(id)),
        ])
    };

    for (denied_json, denied_source) in [
        (
            r#"{"format":"ironpost-call/1","kind":"shell","argv":["rm","-rf","/work/tmp"]}"#,
            rule_source("deny-rm"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"shell","argv":["/bin/rm","-rf","/work/tmp"]}"#,
            rule_source("deny-rm-path"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"shell","argv":["sudo","id"]}"#,
            rule_source("deny-sudo"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"shell","argv":["/usr/bin/sudo","id"]}"#,
            rule_source("deny-sudo-path"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/home/agent/.ssh/id_ed25519"}"#,
            rule_source("deny-ssh-keys"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":".ssh/id_ed25519"}"#,
            rule_source("deny-ssh-keys-rel"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"list","path":"/work/.ssh"}"#,
            rule_source("deny-ssh-dir"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"list","path":".ssh"}"#,
            rule_source("deny-ssh-dir-rel"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/.env.local"}"#,
            rule_source("deny-dotenv-nested"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":".env"}"#,
            rule_source("deny-dotenv-root"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/shadow"}"#,
            rule_source("deny-parent-mid"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"list","path":"/work/.."}"#,
            rule_source("deny-parent-tail"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/out/../../etc/passwd"}"#,
            rule_source("deny-parent-mid"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/var/../etc/passwd"}"#,
            rule_source("deny-move-into-etc"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/work/.env"}"#,
            rule_source("deny-move-into-dotenv-nested"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/home/agent/.ssh/authorized_keys"}"#,
            rule_source("deny-move-into-ssh"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/work/../tmp/escaped"}"#,
            rule_source("deny-move-parent-mid"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"network","method":"GET","url":"https://api.example.test/v1"}"#,
            Value::obj(vec![("type", Value::text("default"))]),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":".ssh/authorized_keys"}"#,
            rule_source("deny-move-into-ssh-rel"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":".env"}"#,
            rule_source("deny-move-into-dotenv-root"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":".."}"#,
            rule_source("deny-parent-exact"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"../outside.txt"}"#,
            rule_source("deny-parent-prefix"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":".."}"#,
            rule_source("deny-move-parent-exact"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"../outside.txt"}"#,
            rule_source("deny-move-parent-prefix"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/work/.."}"#,
            rule_source("deny-move-parent-tail"),
        ),
    ] {
        let call = strict_parse(denied_json).unwrap();
        let decision = evaluate(Some(&policy), None, &call, at);
        assert_eq!(
            decision.get("decision").and_then(Value::as_str),
            Some("deny"),
            "expected deny for {denied_json}"
        );
        assert_eq!(
            decision.get("source"),
            Some(&denied_source),
            "expected source for {denied_json}"
        );
    }

    for (allowed_json, allowed_source) in [
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/src/main.rs"}"#,
            rule_source("allow-work-read"),
        ),
        (
            r#"{"format":"ironpost-call/1","kind":"file","operation":"list","path":"/work/src"}"#,
            rule_source("allow-work-list"),
        ),
    ] {
        let call = strict_parse(allowed_json).unwrap();
        let decision = evaluate(Some(&policy), None, &call, at);
        assert_eq!(
            decision.get("decision").and_then(Value::as_str),
            Some("allow"),
            "expected allow for {allowed_json}"
        );
        assert_eq!(
            decision.get("source"),
            Some(&allowed_source),
            "expected source for {allowed_json}"
        );
    }

    let write_call = strict_parse(
        r#"{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/out/artifact.json"}"#,
    )
    .unwrap();
    let rewrite = evaluate(Some(&policy), None, &write_call, at);
    assert_eq!(
        rewrite.get("decision").and_then(Value::as_str),
        Some("rewrite")
    );
    assert_eq!(
        rewrite
            .get("rewritten_call")
            .and_then(|v| v.get("path"))
            .and_then(Value::as_str),
        Some("/work/staging/out.txt")
    );
    assert_eq!(
        rewrite.get("source"),
        Some(&rule_source("stage-output-writes"))
    );

    let referred =
        strict_parse(r#"{"format":"ironpost-call/1","kind":"shell","argv":["pytest","-q"]}"#)
            .unwrap();
    let escalated = evaluate(Some(&policy), None, &referred, at);
    assert_eq!(
        escalated.get("decision").and_then(Value::as_str),
        Some("escalate")
    );
    assert_eq!(
        escalated.get("source"),
        Some(&Value::obj(vec![
            ("type", Value::text("model")),
            ("rule", Value::text("judge-shell")),
        ]))
    );
}

#[test]
fn operator_guide_and_contract_amendment_satisfy_pc38() {
    let contract_path = repo_root().join("CONTRACT.md");
    let contract = std::fs::read_to_string(&contract_path).expect("CONTRACT.md exists");
    let (_, pc38_section) = contract
        .split_once("## Operator guide, starter policy, runnable quickstarters, and verified install paths amendment")
        .expect("PC-38 amendment section present");
    assert_clean_prose(&contract_path, pc38_section);
    assert_sanitized(&contract_path, pc38_section);

    let guide_path = repo_root().join("docs/GUIDE.md");
    let guide = std::fs::read_to_string(&guide_path).expect("docs/GUIDE.md exists");
    assert_clean_prose(&guide_path, &guide);
    assert_sanitized(&guide_path, &guide);
    // Mechanical consequence of obligation PC-40 licensing bare ironpost Crates.io and PyPI installs at v0.3.0.
    for line in guide.lines() {
        if line.trim().starts_with("cargo install ") {
            assert!(
                !line.contains("--bin "),
                "cargo install must not require --bin: {line}"
            );
        }
    }
    assert!(!guide.contains("tamper-evident"));

    for needle in [
        "ironpost-policy/1",
        "ironpost-call/1",
        "strict_parse",
        "policy error",
        "interpreter",
        "path2",
        "normpath",
        "rewrite",
        "jev-1.14.0",
        "gemini-decision-1",
        "gpt-6-luna",
        "pplx-decider-v1.3",
        "@cf/cloudflare/clef",
        "examples/policies/coding_agent_policy.json",
        "examples/quickstart.rs",
        "examples/agent_gate.py",
        // Mechanical consequence of sibling v0.3.0 rename (mayfly -> mayflybox).
        "arvin",
        "nightlatch",
        "mayflybox",
    ] {
        assert!(guide.contains(needle), "docs/GUIDE.md missing {needle:?}");
    }
}

#[test]
fn readme_install_avoids_third_party_bare_names_and_links_guides() {
    let readme_path = repo_root().join("README.md");
    let readme = std::fs::read_to_string(&readme_path).expect("README.md exists");
    assert_clean_prose(&readme_path, &readme);
    assert_sanitized(&readme_path, &readme);

    // Mechanical consequence of v0.4.1 patch release parity.
    for required in [
        "cargo install ironpost",
        "pip install ironpost",
        "cargo binstall ironpost",
        "https://github.com/david-engelmann/ironpost/releases/tag/v0.4.1",
        "install.sh",
        "cargo install --path .",
        "[docs/GUIDE.md](docs/GUIDE.md)",
        "[examples/README.md](examples/README.md)",
        "[examples/policies/coding_agent_policy.json](examples/policies/coding_agent_policy.json)",
        "[examples/quickstart.rs](examples/quickstart.rs)",
        "[examples/agent_gate.py](examples/agent_gate.py)",
    ] {
        assert!(readme.contains(required), "README.md missing {required:?}");
    }
    for line in readme.lines() {
        if line.trim().starts_with("cargo install ") {
            assert!(
                !line.contains("--bin "),
                "cargo install must not require --bin: {line}"
            );
        }
    }
    assert!(!readme.contains("releases/tag/v0.2.") && !readme.contains("--tag v0.2."));
}

#[test]
fn rust_quickstart_example_runs_end_to_end() {
    let quickstart_path = repo_root().join("examples/quickstart.rs");
    let source = std::fs::read_to_string(&quickstart_path).unwrap();
    assert_sanitized(&quickstart_path, &source);
    assert!(source.contains("Ok(()) => ExitCode::SUCCESS"));
    assert!(source.contains("ExitCode::from(1)"));
    quickstart::run_quickstart().expect("examples/quickstart.rs runs end to end");
}

#[test]
fn python_agent_gate_walkthrough_runs_end_to_end() {
    let script = repo_root().join("examples/agent_gate.py");
    assert_sanitized(&script, &std::fs::read_to_string(&script).unwrap());

    let output = Command::new(find_python())
        .arg(&script)
        .arg("--ironpost-bin")
        .arg(env!("CARGO_BIN_EXE_ironpost"))
        .output()
        .expect("spawn examples/agent_gate.py");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "agent_gate.py failed ({:?}): stdout={stdout} stderr={stderr}",
        output.status.code()
    );
    for needle in [
        "1. read /work/README.md -> allow",
        "/work/staging/out.txt",
        "deny-move-into-etc",
        "(jev-1.14.0)",
        "5. audit sample returned 1 scored allow",
    ] {
        assert!(
            stdout.contains(needle),
            "agent_gate.py stdout missing {needle:?}: {stdout}"
        );
    }
}

#[test]
fn visual_assets_contributing_issue_forms_and_bindings_doc_satisfy_pc39() {
    let contract_path = repo_root().join("CONTRACT.md");
    let contract = std::fs::read_to_string(&contract_path).expect("CONTRACT.md exists");
    let (_, pc39_section) = contract
        .split_once(
            "## Visual architecture, contributor guide, issue forms, and workspace rustdoc amendment",
        )
        .expect("PC-39 amendment section present");
    assert_clean_prose(&contract_path, pc39_section);
    assert_sanitized(&contract_path, pc39_section);
    assert!(pc39_section.contains("Obligation PC-39"));

    for rel in [
        "docs/assets/hero.svg",
        "docs/assets/architecture.svg",
        "docs/assets/safety-stack.svg",
        "docs/assets/social-card.svg",
    ] {
        let svg_path = repo_root().join(rel);
        let svg = std::fs::read_to_string(&svg_path).unwrap_or_else(|_| panic!("{rel} exists"));
        assert_sanitized(&svg_path, &svg);
        assert!(!svg.contains('\u{2014}') && !svg.contains('\u{2013}'));
        assert!(svg.contains("<svg ") && svg.contains("viewBox=") && svg.contains("</svg>"));
        let status = Command::new(find_python())
            .args([
                "-c",
                "import sys, xml.etree.ElementTree as ET; root = ET.parse(sys.argv[1]).getroot(); assert root.tag in ('{http://www.w3.org/2000/svg}svg', 'svg') and 'viewBox' in root.attrib",
            ])
            .arg(&svg_path)
            .status()
            .expect("parse SVG with ElementTree");
        assert!(status.success(), "{rel} failed strict XML SVG parse");
        assert!(
            svg.contains("prefers-color-scheme: dark"),
            "{rel} missing dark theme rule"
        );
        assert!(
            svg.contains("prefers-color-scheme: light"),
            "{rel} missing light theme rule"
        );
    }
    // Mechanical consequence of v0.4.1 patch release parity.
    let hero_svg = std::fs::read_to_string(repo_root().join("docs/assets/hero.svg")).unwrap();
    assert!(hero_svg.contains(">v0.4.1</text>") && hero_svg.contains("ironpost"));
    let reject_notsvg = Command::new(find_python())
        .args([
            "-c",
            "import xml.etree.ElementTree as ET; root = ET.fromstring('<notsvg viewBox=\"0 0 1 1\"><svg/></notsvg>'); assert root.tag in ('{http://www.w3.org/2000/svg}svg', 'svg')",
        ])
        .output()
        .expect("negative SVG root check");
    assert!(!reject_notsvg.status.success());
    let arch_svg = std::fs::read_to_string(repo_root().join("docs/assets/architecture.svg"))
        .expect("architecture.svg");
    assert!(arch_svg.contains("default model jev-1.14.0, judge bound at 30s"));
    assert!(!arch_svg.contains("(30s bound)"));

    // Mechanical consequence of obligation PC-40 advancing ironpost to v0.3.0
    // and publishing ironpost on crates.io and docs.rs (so shields.io/crates/ is now expected).
    let readme = std::fs::read_to_string(repo_root().join("README.md")).expect("README.md");
    for needle in [
        "![ironpost overview](docs/assets/hero.svg)",
        "![ironpost architecture](docs/assets/architecture.svg)",
        "![ironpost safety stack](docs/assets/safety-stack.svg)",
        "## Architecture",
        "ironpost-decision/2",
        "judgment.threshold",
        "ci.yml/badge.svg",
        "portability.yml/badge.svg",
        "crates.io/crates/ironpost",
        "docs.rs/ironpost",
        "img.shields.io/github/v/release/david-engelmann/ironpost",
        "rust-1.91%2B-orange.svg",
        "license-MIT-blue.svg",
        "[Install](#install)",
        "[Quickstart](#quickstart)",
        "[Architecture](#architecture)",
        "[Usage](#usage)",
        "[Guides and examples](#guides-and-examples)",
        "[Operator Guide](docs/GUIDE.md)",
        "[Contributing](CONTRIBUTING.md)",
        "[Contract](CONTRACT.md)",
        "[CONTRIBUTING.md](CONTRIBUTING.md)",
        "[SECURITY.md](SECURITY.md)",
    ] {
        assert!(readme.contains(needle), "README.md missing {needle:?}");
    }
    let (_, after_arch) = readme
        .split_once("\n## Architecture\n")
        .expect("Architecture section present");
    let (arch_body, _) = after_arch
        .split_once("\n## Usage\n")
        .expect("Usage section follows Architecture");
    assert!(
        !arch_body.contains("```"),
        "## Architecture must not contain raw code fences that perturb README JSON pins"
    );
    // Mechanical consequence of obligation PC-40 publishing ironpost on crates.io and docs.rs at v0.3.0;
    // repo-wide absence of legacy working names is pinned in tests/setup.rs.

    let guide = std::fs::read_to_string(repo_root().join("docs/GUIDE.md")).expect("docs/GUIDE.md");
    assert!(guide.contains("![ironpost architecture](assets/architecture.svg)"));

    let contrib_path = repo_root().join("CONTRIBUTING.md");
    let contrib = std::fs::read_to_string(&contrib_path).expect("CONTRIBUTING.md exists");
    assert_clean_prose(&contrib_path, &contrib);
    assert_sanitized(&contrib_path, &contrib);
    for needle in [
        "1.91",
        "CONTRACT.md",
        "Signed-off-by",
        "cargo test --locked",
        "codepoint_scan",
        "clippy",
        "cargo doc --locked --no-deps",
        "tests/test_binding_smoke.py",
        "U+2014",
        "U+2013",
        "SYNTHETIC-TEST-VALUE-",
        "[SECURITY.md](SECURITY.md)",
    ] {
        assert!(
            contrib.contains(needle),
            "CONTRIBUTING.md missing {needle:?}"
        );
    }

    fn valid_issue_form_yaml(text: &str) -> bool {
        if text.trim().is_empty() || text.contains('\t') {
            return false;
        }
        let mut block_indent: Option<usize> = None;
        for raw in text.lines() {
            if raw.trim().is_empty() || raw.trim_start().starts_with('#') {
                continue;
            }
            let indent = raw.len() - raw.trim_start().len();
            if indent % 2 != 0 {
                return false;
            }
            if let Some(min_indent) = block_indent {
                if indent > min_indent {
                    continue;
                }
                block_indent = None;
            }
            let trimmed = raw.trim();
            let rest = trimmed.strip_prefix("- ").unwrap_or(trimmed);
            let Some((_, val)) = rest.split_once(':') else {
                return false;
            };
            let v = val.trim();
            if v == "|" || v == ">" {
                block_indent = Some(indent);
                continue;
            }
            if !valid_yaml_value(v) {
                return false;
            }
        }
        true
    }
    fn valid_yaml_tail(tail: &str) -> bool {
        let trimmed = tail.trim_start();
        trimmed.is_empty() || trimmed.starts_with('#')
    }
    fn valid_double_quote_escape<I: Iterator<Item = char>>(chars: &mut I) -> bool {
        let Some(esc) = chars.next() else {
            return false;
        };
        let hex_len = match esc {
            '0' | 'a' | 'b' | 't' | '\t' | 'n' | 'v' | 'f' | 'r' | 'e' | ' ' | '"' | '/' | '\\'
            | 'N' | '_' | 'L' | 'P' => 0,
            'x' => 2,
            'u' => 4,
            'U' => 8,
            _ => return false,
        };
        for _ in 0..hex_len {
            match chars.next() {
                Some(h) if h.is_ascii_hexdigit() => {}
                _ => return false,
            }
        }
        true
    }
    fn valid_yaml_value(v: &str) -> bool {
        if v.is_empty() {
            return true;
        }
        if let Some(rest) = v.strip_prefix('\'') {
            let mut chars = rest.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '\'' {
                    if chars.peek() == Some(&'\'') {
                        chars.next();
                    } else {
                        let rem: String = chars.collect();
                        return valid_yaml_tail(&rem);
                    }
                }
            }
            return false;
        }
        if let Some(rest) = v.strip_prefix('"') {
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    if !valid_double_quote_escape(&mut chars) {
                        return false;
                    }
                } else if c == '"' {
                    let rem: String = chars.collect();
                    return valid_yaml_tail(&rem);
                }
            }
            return false;
        }
        if v.starts_with('[') {
            let mut depth = 0usize;
            let mut chars = v.chars().peekable();
            let mut expect_elem = true;
            let mut after_elem = false;
            while let Some(c) = chars.next() {
                if c.is_whitespace() {
                    continue;
                }
                if c == '#' {
                    return depth == 0;
                }
                if after_elem {
                    if c == ',' && depth > 0 {
                        expect_elem = true;
                        after_elem = false;
                        continue;
                    } else if c == ']' && depth > 0 {
                        depth -= 1;
                        if depth == 0 {
                            let rem: String = chars.collect();
                            return valid_yaml_tail(&rem);
                        }
                        continue;
                    } else {
                        return false;
                    }
                }
                if expect_elem {
                    if c == '[' {
                        depth += 1;
                        continue;
                    } else if c == ']' && depth > 0 {
                        depth -= 1;
                        if depth == 0 {
                            let rem: String = chars.collect();
                            return valid_yaml_tail(&rem);
                        }
                        expect_elem = false;
                        after_elem = true;
                        continue;
                    } else if c == '\'' {
                        let mut closed = false;
                        while let Some(sc) = chars.next() {
                            if sc == '\'' {
                                if chars.peek() == Some(&'\'') {
                                    chars.next();
                                } else {
                                    closed = true;
                                    break;
                                }
                            }
                        }
                        if !closed {
                            return false;
                        }
                        expect_elem = false;
                        after_elem = true;
                        continue;
                    } else if c == '"' {
                        let mut closed = false;
                        while let Some(dc) = chars.next() {
                            if dc == '\\' {
                                if !valid_double_quote_escape(&mut chars) {
                                    return false;
                                }
                            } else if dc == '"' {
                                closed = true;
                                break;
                            }
                        }
                        if !closed {
                            return false;
                        }
                        expect_elem = false;
                        after_elem = true;
                        continue;
                    } else if c == ',' {
                        return false;
                    } else {
                        while let Some(&pc) = chars.peek() {
                            if pc == ',' || pc == ']' || pc == '[' {
                                break;
                            }
                            if pc.is_whitespace() {
                                chars.next();
                                if chars.peek() == Some(&'#') {
                                    return false;
                                }
                                continue;
                            }
                            chars.next();
                        }
                        expect_elem = false;
                        after_elem = true;
                        continue;
                    }
                }
            }
            return false;
        }
        let mut chars = v.chars().peekable();
        let mut prev_ws = false;
        while let Some(c) = chars.next() {
            if c == '#' && prev_ws {
                break;
            }
            if c == ':' {
                match chars.peek() {
                    None => return false,
                    Some(next) if next.is_whitespace() => return false,
                    _ => {}
                }
            }
            prev_ws = c.is_whitespace();
        }
        true
    }
    assert!(!valid_issue_form_yaml("name: Bug report\nbroken: [\n"));
    assert!(!valid_issue_form_yaml("name: Bug report\n\tbad: true\n"));
    assert!(!valid_issue_form_yaml("name: Bug report\ntitle: '[bug]\n"));
    assert!(!valid_issue_form_yaml("name: Bug report\ntitle: '''\n"));
    assert!(!valid_issue_form_yaml("name: Bug report\ntitle: 'bug''\n"));
    assert!(!valid_issue_form_yaml(
        "name: Bug report\ntitle: 'bug'oops'\n"
    ));
    assert!(!valid_issue_form_yaml(
        "name: Bug report\nlabels: ['enhancement]\n"
    ));
    assert!(!valid_issue_form_yaml(
        "name: Bug report\ntitle: \"bug\\\"\n"
    ));
    assert!(!valid_issue_form_yaml("name: Bug report\ntitle: \"\\q\"\n"));
    assert!(!valid_issue_form_yaml(
        "name: Bug report\nlabels: [\"\\u12\"]\n"
    ));
    assert!(valid_issue_form_yaml(
        "name: Bug report\ntitle: '[bug]' # comment\n"
    ));
    assert!(valid_issue_form_yaml(
        "name: Bug report\ntitle: 'it''s ok'\n"
    ));
    assert!(valid_issue_form_yaml(
        "name: Bug report\ntitle: \"don't\"\n"
    ));
    assert!(valid_issue_form_yaml(
        "name: Bug report\ndescription: Explain \"expected\" behavior\n"
    ));
    assert!(valid_issue_form_yaml(
        "name: Bug report\ndescription: Use [workspace] paths\n"
    ));
    assert!(valid_issue_form_yaml(
        "name: Bug report\nlabels: [don't, team's-label]\n"
    ));

    for (rel, markers) in [
        (
            ".github/ISSUE_TEMPLATE/bug_report.yml",
            &[
                "name: Bug report",
                "SECURITY.md",
                "ironpost --version",
                // Mechanical consequence of v0.4.1 patch release parity.
                "placeholder: \"ironpost 0.4.1\"",
            ][..],
        ),
        (
            ".github/ISSUE_TEMPLATE/feature_request.yml",
            &[
                "name: Feature or contract proposal",
                "SECURITY.md",
                "CONTRACT.md",
            ][..],
        ),
        (
            ".github/ISSUE_TEMPLATE/config.yml",
            &[
                "contact_links:",
                "https://github.com/david-engelmann/ironpost/security/advisories/new",
            ][..],
        ),
    ] {
        let p = repo_root().join(rel);
        let yml = std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{rel} exists"));
        assert_sanitized(&p, &yml);
        assert!(!yml.contains('\u{2014}') && !yml.contains('\u{2013}'));
        assert!(valid_issue_form_yaml(&yml), "{rel} failed YAML check");
        // Mechanical consequence of obligation PC-40 updating issue templates to ironpost 0.3.0;
        // repo-wide absence of legacy working names is pinned in tests/setup.rs.
        for m in markers {
            assert!(yml.contains(m), "{rel} missing {m:?}");
        }
    }

    let bindings_toml = std::fs::read_to_string(repo_root().join("bindings/Cargo.toml"))
        .expect("bindings/Cargo.toml");
    let (_, lib_section) = bindings_toml
        .split_once("[lib]")
        .expect("[lib] section in bindings/Cargo.toml");
    let lib_block = lib_section.split("\n[").next().unwrap_or(lib_section);
    assert!(
        lib_block.lines().any(|l| l.trim() == "doc = false"),
        "bindings/Cargo.toml [lib] must set doc = false"
    );
}

#[test]
fn pc40_contract_docs_index_examples_index_and_handbook_are_clean() {
    let contract_path = repo_root().join("CONTRACT.md");
    let contract = std::fs::read_to_string(&contract_path).unwrap();
    let (_, pc40_section) = contract
        .split_once("## Workspace scanner isolation, shell completions, operator handbook, and v0.3.0 amendment")
        .expect("PC-40 section present");
    assert_clean_prose(&contract_path, pc40_section);
    assert_sanitized(&contract_path, pc40_section);
    assert!(pc40_section.contains("Obligation PC-40"));

    for rel in [
        "docs/README.md",
        "examples/README.md",
        "book/src/README.md",
        "book/src/quickstart.md",
        "book/src/guide.md",
        "book/src/architecture.md",
        "book/src/system-one-judges.md",
        "book/src/formats.md",
        "book/src/cli-reference.md",
        "book/src/mcp-and-plugins.md",
        "book/src/integration.md",
        "book/src/playground.md",
        "book/src/benchmarks.md",
        "book/src/security.md",
        "CODE_OF_CONDUCT.md",
    ] {
        let p = repo_root().join(rel);
        let text = std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{rel} exists"));
        assert_clean_prose(&p, &text);
        assert_sanitized(&p, &text);
    }

    let (_, pc41_section) = contract
        .split_once(
            "## Supply-chain, cross-platform installers, and deterministic benchmarks amendment",
        )
        .expect("PC-41 section present");
    assert_clean_prose(&contract_path, pc41_section);
    assert_sanitized(&contract_path, pc41_section);
    assert!(pc41_section.contains("Obligation PC-41"));

    let (_, pc42_section) = contract
        .split_once("## Policy validation summary and read-only explanation amendment")
        .expect("PC-42 section present");
    assert_clean_prose(&contract_path, pc42_section);
    assert_sanitized(&contract_path, pc42_section);
    assert!(pc42_section.contains("Obligation PC-42"));

    let (_, pc43_section) = contract
        .split_once(
            "## MCP server, multi-client AI plugins, agent skill, and standalone hook recipes amendment",
        )
        .expect("PC-43 section present");
    assert_clean_prose(&contract_path, pc43_section);
    assert_sanitized(&contract_path, pc43_section);
    assert!(pc43_section.contains("Obligation PC-43"));
}

#[test]
fn pc43_claude_code_hook_plugins_and_skill_work_offline() {
    let hook = repo_root().join("examples/hooks/claude_code_pretooluse.py");
    let loop_ex = repo_root().join("examples/hooks/python_tool_loop.py");
    assert_sanitized(&hook, &std::fs::read_to_string(&hook).unwrap());
    assert_sanitized(&loop_ex, &std::fs::read_to_string(&loop_ex).unwrap());

    let policy = repo_root().join("examples/policies/coding_agent_policy.json");
    let bin = env!("CARGO_BIN_EXE_ironpost");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("ironpost-hook-test-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log_path = dir.join("hook-audit.jsonl");

    let run_hook = |stdin_json: &str| -> Value {
        use std::io::Write;
        use std::process::Stdio;
        let mut child = Command::new(find_python())
            .arg(&hook)
            .args([
                "--policy",
                &policy.display().to_string(),
                "--log",
                &log_path.display().to_string(),
                "--ironpost-bin",
                bin,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(stdin_json.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "hook exited {:?}: {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );
        strict_parse(&String::from_utf8_lossy(&out.stdout)).unwrap()
    };

    // 1. Bash rm -rf -> deny
    let bash_deny = run_hook(r#"{"tool_name":"Bash","tool_input":{"command":"rm -rf /work/tmp"}}"#);
    assert_eq!(
        bash_deny
            .get("hookSpecificOutput")
            .and_then(|h| h.get("permissionDecision"))
            .and_then(Value::as_str),
        Some("deny")
    );

    // 2. Read /work/README.md -> allow
    let read_allow =
        run_hook(r#"{"tool_name":"Read","tool_input":{"file_path":"/work/README.md"}}"#);
    assert_eq!(
        read_allow
            .get("hookSpecificOutput")
            .and_then(|h| h.get("permissionDecision"))
            .and_then(Value::as_str),
        Some("allow")
    );

    // 3. Write /work/out/report.txt -> allow with updatedInput rewriting file_path to staging
    let write_rewrite = run_hook(
        r#"{"tool_name":"Write","tool_input":{"file_path":"/work/out/report.txt","content":"hi"}}"#,
    );
    let hso = write_rewrite.get("hookSpecificOutput").unwrap();
    assert_eq!(
        hso.get("permissionDecision").and_then(Value::as_str),
        Some("allow")
    );
    assert_eq!(
        hso.get("updatedInput")
            .and_then(|u| u.get("file_path"))
            .and_then(Value::as_str),
        Some("/work/staging/out.txt")
    );

    // 4. WebFetch -> deny (default deny)
    let web_deny =
        run_hook(r#"{"tool_name":"WebFetch","tool_input":{"url":"https://example.test/"}}"#);
    assert_eq!(
        web_deny
            .get("hookSpecificOutput")
            .and_then(|h| h.get("permissionDecision"))
            .and_then(Value::as_str),
        Some("deny")
    );

    // 5. Malformed stdin JSON -> fail-closed deny
    let bad_stdin = run_hook(r#"{"tool_name":"Read","tool_name":"Write"}"#);
    assert_eq!(
        bad_stdin
            .get("hookSpecificOutput")
            .and_then(|h| h.get("permissionDecision"))
            .and_then(Value::as_str),
        Some("deny")
    );

    let _ = std::fs::remove_dir_all(&dir);

    for rel in [
        ".claude-plugin/plugin.json",
        ".claude-plugin/marketplace.json",
        ".codex-plugin/plugin.json",
        ".cursor-plugin/plugin.json",
        ".cursor-plugin/marketplace.json",
    ] {
        let p = repo_root().join(rel);
        let raw = std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{rel} exists"));
        assert_sanitized(&p, &raw);
        let parsed = strict_parse(&raw).unwrap_or_else(|_| panic!("{rel} strict JSON failed"));
        assert!(parsed.as_object().is_some());
    }
    let skill_path = repo_root().join("skills/ironpost/SKILL.md");
    let skill = std::fs::read_to_string(&skill_path).unwrap();
    assert_sanitized(&skill_path, &skill);
    assert!(skill.starts_with("---\nname: ironpost\ndescription: "));
    assert!(!skill.contains('\u{2014}') && !skill.contains('\u{2013}'));
    assert!(repo_root().join("docs/media/icon.png").is_file());
    assert!(repo_root().join("docs/media/icon.svg").is_file());
    assert!(repo_root().join(".codexignore").is_file());
    assert!(repo_root().join("requirements.lock").is_file());
}

#[test]
fn pc45_visual_assets_media_script_and_handbook() {
    let contract_path = repo_root().join("CONTRACT.md");
    let contract = std::fs::read_to_string(&contract_path).unwrap();
    for heading in [
        "## Browser WASM policy playground amendment",
        "## Brand visual architecture, storefront documentation, 12-chapter handbook, and v0.4.0 launch parity amendment",
    ] {
        let (_, section) = contract
            .split_once(heading)
            .unwrap_or_else(|| panic!("missing contract heading {heading}"));
        assert_clean_prose(&contract_path, section);
        assert_sanitized(&contract_path, section);
    }

    let check = Command::new(find_python())
        .args(["scripts/media/render_assets.py", "--check"])
        .current_dir(repo_root())
        .output()
        .expect("run render_assets.py --check");
    assert!(
        check.status.success(),
        "render_assets.py --check failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );

    let summary = std::fs::read_to_string(repo_root().join("book/src/SUMMARY.md")).unwrap();
    let chapter_count = summary
        .lines()
        .filter(|l| l.trim_start().starts_with("- ["))
        .count();
    assert_eq!(
        chapter_count, 12,
        "book/src/SUMMARY.md must index 12 chapters"
    );

    let readme = std::fs::read_to_string(repo_root().join("README.md")).unwrap();
    for required in [
        "docs/media/demo.gif",
        "docs/media/ironpost-lockup-dark.svg",
        "docs/media/how-it-works-dark.svg",
        "docs/media/referral-envelope-dark.svg",
        "david-engelmann.github.io/ironpost/playground/",
        "## Measured throughput",
        "install.ps1",
        "packaging/homebrew/ironpost.rb",
    ] {
        assert!(readme.contains(required), "README.md missing {required}");
    }
}
