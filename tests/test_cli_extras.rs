use std::path::PathBuf;
use std::process::Command;

use onrecord::store::{
    add_to_str, check_str, due_from_str, get_from_str, inspect_str, subject_from_str, AddClaim,
    RecPath, Store,
};
use onrecord::value::{Text, Value};

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_onrecord")
}

struct TmpDir(PathBuf);

impl TmpDir {
    fn new(name: &str) -> Self {
        let mut dir = std::env::temp_dir();
        let pid = std::process::id();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        dir.push(format!("onrecord-cli-extras-{name}-{pid}-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        TmpDir(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TmpDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn version_flags_print_package_version() {
    for flag in ["-V", "--version"] {
        let out = Command::new(bin_path()).arg(flag).output().unwrap();
        assert_eq!(out.status.code(), Some(0));
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert_eq!(stdout, format!("onrecord {}\n", env!("CARGO_PKG_VERSION")));
        assert!(out.stderr.is_empty());
    }
    let bad = Command::new(bin_path())
        .arg("--version=1")
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
}

#[test]
fn subject_and_due_fail_on_conflict() {
    let tmp = TmpDir::new("conflict");
    let rec = tmp.path("record.jsonl");
    let store = Store::new(RecPath::new(rec.to_str().unwrap()));
    let ev = Value::Array(vec![Value::Object(vec![
        (
            Text::from_str("source"),
            Value::Str(Text::from_str("trace")),
        ),
        (
            Text::from_str("reference"),
            Value::Str(Text::from_str("r1")),
        ),
    ])]);

    let id1 = store
        .add(AddClaim {
            text: Text::from_str("Deploy healthy"),
            asserter: Text::from_str("agent-a"),
            asserted_at: Text::from_str("2026-01-01T00:00:00Z"),
            evidence: ev.clone(),
            supersedes: None,
            subject: Some(Text::from_str("deploy")),
            due: Some(Text::from_str("2026-02-01")),
            extra: Vec::new(),
        })
        .unwrap();
    let _id2 = store
        .add(AddClaim {
            text: Text::from_str("Single solo claim"),
            asserter: Text::from_str("agent-a"),
            asserted_at: Text::from_str("2026-01-01T00:00:00Z"),
            evidence: ev.clone(),
            supersedes: None,
            subject: Some(Text::from_str("solo")),
            due: Some(Text::from_str("2026-03-01")),
            extra: Vec::new(),
        })
        .unwrap();

    // No conflict yet on solo or deploy
    let out_solo = Command::new(bin_path())
        .args([
            "subject",
            "--fail-on-conflict",
            rec.to_str().unwrap(),
            "solo",
        ])
        .output()
        .unwrap();
    assert_eq!(out_solo.status.code(), Some(0));

    let out_due_ok = Command::new(bin_path())
        .args([
            "due",
            "--fail-on-conflict",
            rec.to_str().unwrap(),
            "2026-04-01",
        ])
        .output()
        .unwrap();
    assert_eq!(out_due_ok.status.code(), Some(0));

    // Add competing claim on deploy
    let _id3 = store
        .add(AddClaim {
            text: Text::from_str("Deploy returning 502"),
            asserter: Text::from_str("agent-b"),
            asserted_at: Text::from_str("2026-01-02T00:00:00Z"),
            evidence: ev,
            supersedes: None,
            subject: Some(Text::from_str("deploy")),
            due: Some(Text::from_str("2026-02-05")),
            extra: Vec::new(),
        })
        .unwrap();
    assert!(id1.starts_with("claim-"));

    // Without flag: exit 0
    let out_no_flag = Command::new(bin_path())
        .args(["subject", rec.to_str().unwrap(), "deploy"])
        .output()
        .unwrap();
    assert_eq!(out_no_flag.status.code(), Some(0));

    // With --fail-on-conflict: prints JSON and exits 1
    let out_subj_fail = Command::new(bin_path())
        .args([
            "subject",
            "--fail-on-conflict",
            rec.to_str().unwrap(),
            "deploy",
        ])
        .output()
        .unwrap();
    assert_eq!(out_subj_fail.status.code(), Some(1));
    let parsed_subj =
        onrecord::json::parse(&String::from_utf8(out_subj_fail.stdout).unwrap()).unwrap();
    assert_eq!(parsed_subj.get("conflict"), Some(&Value::Bool(true)));

    let out_due_fail = Command::new(bin_path())
        .args([
            "due",
            "--fail-on-conflict",
            rec.to_str().unwrap(),
            "2026-02-15",
        ])
        .output()
        .unwrap();
    assert_eq!(out_due_fail.status.code(), Some(1));
    let parsed_due =
        onrecord::json::parse(&String::from_utf8(out_due_fail.stdout).unwrap()).unwrap();
    assert!(parsed_due.get("conflicts").is_some());
}

#[test]
fn completions_and_mcp_config_subcommands() {
    for (shell, needle) in [
        ("bash", "_onrecord()"),
        ("zsh", "#compdef onrecord"),
        ("fish", "complete -c onrecord"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let out = Command::new(bin_path())
            .args(["completions", shell])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        let body = String::from_utf8(out.stdout).unwrap();
        assert!(body.contains(needle), "missing {needle} for {shell}");
    }
    let bad_shell = Command::new(bin_path())
        .args(["completions", "tcsh"])
        .output()
        .unwrap();
    assert_eq!(bad_shell.status.code(), Some(1));

    for (client, needle) in [
        ("claude-code", "\"mcpServers\""),
        ("cursor", "\"onrecord\""),
        ("codex", "[mcp_servers.onrecord]"),
        ("gemini", "\"command\": \"onrecord\""),
    ] {
        let out = Command::new(bin_path())
            .args(["mcp-config", client])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        let body = String::from_utf8(out.stdout).unwrap();
        assert!(body.contains(needle), "missing {needle} for {client}");
    }
    let bad_client = Command::new(bin_path())
        .args(["mcp-config", "unknown"])
        .output()
        .unwrap();
    assert_eq!(bad_client.status.code(), Some(1));
}

#[test]
fn in_memory_api_matches_store_and_preserves_fork_order() {
    let ev = Value::Array(vec![Value::Object(vec![
        (
            Text::from_str("source"),
            Value::Str(Text::from_str("trace")),
        ),
        (
            Text::from_str("reference"),
            Value::Str(Text::from_str("t1")),
        ),
    ])]);

    let (id1, j1) = add_to_str(
        "",
        AddClaim {
            text: Text::from_str("Alpha claim"),
            asserter: Text::from_str("agent-a"),
            asserted_at: Text::from_str("2026-01-01T00:00:00Z"),
            evidence: ev.clone(),
            supersedes: None,
            subject: Some(Text::from_str("alpha")),
            due: Some(Text::from_str("2026-02-01")),
            extra: Vec::new(),
        },
    )
    .unwrap();
    let (id2, j2) = add_to_str(
        &j1,
        AddClaim {
            text: Text::from_str("Alpha updated"),
            asserter: Text::from_str("agent-a"),
            asserted_at: Text::from_str("2026-01-02T00:00:00Z"),
            evidence: ev.clone(),
            supersedes: Some(Text::from_str(&id1)),
            subject: None,
            due: Some(Text::from_str("2026-02-10")),
            extra: Vec::new(),
        },
    )
    .unwrap();

    assert!(check_str(&j2).is_empty());
    let got = get_from_str(&j2, &id2).unwrap();
    assert_eq!(got.get("chain").unwrap().as_array().unwrap().len(), 2);

    // Subject inheritance (OR-8b)
    let subj = subject_from_str(&j2, "alpha").unwrap();
    assert_eq!(
        subj.get("claim").unwrap().get("id"),
        Some(&Value::Str(Text::from_str(&id2)))
    );

    let due = due_from_str(&j2, "2026-02-15").unwrap();
    assert_eq!(due.get("due").unwrap().as_array().unwrap().len(), 1);

    let summary = inspect_str(&j2);
    assert_eq!(summary.get("sound"), Some(&Value::Bool(true)));
    assert_eq!(summary.get("claim_count"), Some(&Value::Int("2".into())));

    // Hand-constructed fork preserves detection in O(N)
    let (_, bad_line) = add_to_str(
        &j1,
        AddClaim {
            text: Text::from_str("Forking second head"),
            asserter: Text::from_str("agent-b"),
            asserted_at: Text::from_str("2026-01-03T00:00:00Z"),
            evidence: ev.clone(),
            supersedes: Some(Text::from_str(&id1)),
            subject: Some(Text::from_str("alpha")),
            due: None,
            extra: Vec::new(),
        },
    )
    .unwrap();
    let forked_line = bad_line.lines().nth(1).unwrap();
    let mut forked_jsonl = j2.clone();
    forked_jsonl.push_str(forked_line);
    forked_jsonl.push('\n');
    let defects = check_str(&forked_jsonl);
    assert!(defects.iter().any(|d| d.contains("a fork")));

    // Nested duplicate keys inside AddClaim.extra are refused cleanly before appending
    let err_dup = add_to_str(
        "",
        AddClaim {
            text: Text::from_str("Nested dup check"),
            asserter: Text::from_str("agent-a"),
            asserted_at: Text::from_str("2026-01-01T00:00:00Z"),
            evidence: ev,
            supersedes: None,
            subject: None,
            due: None,
            extra: vec![(
                Text::from_str("meta"),
                Value::Object(vec![
                    (Text::from_str("k"), Value::Int("1".into())),
                    (Text::from_str("k"), Value::Int("2".into())),
                ]),
            )],
        },
    )
    .unwrap_err();
    assert!(err_dup.text().contains("duplicate key"));
}
