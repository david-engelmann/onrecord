//! WebAssembly bindings for the zero-server onrecord Claim Ledger & Tamper Lab.

use onrecord::emit::{dumps_view, Mode};
use onrecord::{
    add_to_str, due_from_str, get_from_str, inspect_str, subject_from_str, AddClaim, Text, Value,
};
use wasm_bindgen::prelude::*;

fn to_pretty_json(value: &Value) -> String {
    match dumps_view(value, Mode::Strict) {
        Ok(bytes) => String::from_utf8(bytes).unwrap_or_else(|_| "{}".to_string()),
        Err(_) => "{}".to_string(),
    }
}

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (Text::from_str(k), v))
            .collect(),
    )
}

fn ok_doc(doc: Value) -> String {
    to_pretty_json(&obj(vec![("ok", Value::Bool(true)), ("document", doc)]))
}

fn err_doc(msg: &str) -> String {
    to_pretty_json(&obj(vec![
        ("ok", Value::Bool(false)),
        ("error", Value::Str(Text::from_str(msg))),
    ]))
}

/// Inspect a JSONL ledger string, returning soundness, line defects, claims with live status,
/// resolved subjects, and conflicts.
#[wasm_bindgen]
pub fn inspect_ledger_json(jsonl: &str) -> String {
    to_pretty_json(&inspect_str(jsonl))
}

/// Query live claims and conflicts for `subject` on an in-memory JSONL ledger.
#[wasm_bindgen]
pub fn query_subject_json(jsonl: &str, subject: &str) -> String {
    match subject_from_str(jsonl, subject) {
        Ok(doc) => ok_doc(doc),
        Err(err) => err_doc(&err.text()),
    }
}

/// List live claims due on or before `as_of` (`YYYY-MM-DD`) on an in-memory JSONL ledger.
#[wasm_bindgen]
pub fn query_due_json(jsonl: &str, as_of: &str) -> String {
    match due_from_str(jsonl, as_of) {
        Ok(doc) => ok_doc(doc),
        Err(err) => err_doc(&err.text()),
    }
}

/// Retrieve one claim and its supersession chain by ID on an in-memory JSONL ledger.
#[wasm_bindgen]
pub fn get_claim_json(jsonl: &str, claim_id: &str) -> String {
    match get_from_str(jsonl, claim_id) {
        Ok(doc) => ok_doc(doc),
        Err(err) => err_doc(&err.text()),
    }
}

/// Validate and append a claim onto `jsonl`, returning `{ "ok": true, "id": ..., "jsonl": ... }`
/// or `{ "ok": false, "error": ... }`.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn add_claim_json(
    jsonl: &str,
    text: &str,
    asserter: &str,
    asserted_at: &str,
    evidence_spec: &str,
    supersedes: &str,
    subject: &str,
    due: &str,
) -> String {
    let mut evidence_items: Vec<Value> = Vec::new();
    for raw in evidence_spec
        .split(['\n', ','])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let Some((src, ref_val)) = raw.split_once(':') else {
            return err_doc(&format!(
                "evidence must name a source and a reference, {raw}"
            ));
        };
        let src = src.trim();
        let ref_val = ref_val.trim();
        if src.is_empty() || ref_val.is_empty() {
            return err_doc(&format!(
                "evidence must name a source and a reference, {raw}"
            ));
        }
        evidence_items.push(obj(vec![
            ("source", Value::Str(Text::from_str(src))),
            ("reference", Value::Str(Text::from_str(ref_val))),
        ]));
    }
    let opt = |s: &str| {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(Text::from_str(trimmed))
        }
    };
    let req = AddClaim {
        text: Text::from_str(text.trim()),
        asserter: Text::from_str(asserter.trim()),
        asserted_at: Text::from_str(asserted_at.trim()),
        evidence: Value::Array(evidence_items),
        supersedes: opt(supersedes),
        subject: opt(subject),
        due: opt(due),
        extra: Vec::new(),
    };
    match add_to_str(jsonl, req) {
        Ok((id, updated)) => to_pretty_json(&obj(vec![
            ("ok", Value::Bool(true)),
            ("id", Value::Str(Text::from_str(&id))),
            ("jsonl", Value::Str(Text::from_str(&updated))),
        ])),
        Err(err) => err_doc(&err.text()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use onrecord::json::parse;

    #[test]
    fn add_inspect_query_and_tamper_round_trip() {
        let r1 = parse(&add_claim_json(
            "",
            "Deploy v1 failed",
            "agent-a",
            "2026-01-10T09:00:00Z",
            "trace:run-1",
            "",
            "deploy",
            "2026-01-15",
        ))
        .unwrap();
        assert_eq!(r1.get("ok"), Some(&Value::Bool(true)));
        let id1 = r1
            .get("id")
            .and_then(|v| match v {
                Value::Str(t) => t.as_str(),
                _ => None,
            })
            .unwrap();
        let j1 = match r1.get("jsonl").unwrap() {
            Value::Str(t) => t.as_str().unwrap(),
            _ => unreachable!(),
        };

        let r2 = parse(&add_claim_json(
            &j1,
            "Deploy v2 passed",
            "agent-a",
            "2026-01-11T09:00:00Z",
            "trace:run-2, log:rollout-2",
            &id1,
            "deploy",
            "2026-01-25",
        ))
        .unwrap();
        assert_eq!(r2.get("ok"), Some(&Value::Bool(true)));
        let j2 = match r2.get("jsonl").unwrap() {
            Value::Str(t) => t.as_str().unwrap(),
            _ => unreachable!(),
        };

        let insp = parse(&inspect_ledger_json(&j2)).unwrap();
        assert_eq!(insp.get("sound"), Some(&Value::Bool(true)));

        // Fork attempt refused
        let fork = parse(&add_claim_json(
            &j2,
            "Fork attempt",
            "agent-b",
            "2026-01-11T10:00:00Z",
            "trace:run-3",
            &id1,
            "deploy",
            "",
        ))
        .unwrap();
        assert_eq!(fork.get("ok"), Some(&Value::Bool(false)));

        // Tamper line 1 caught
        let tampered = j2.replacen("Deploy v1 failed", "Deploy v1 passed", 1);
        let bad_insp = parse(&inspect_ledger_json(&tampered)).unwrap();
        assert_eq!(bad_insp.get("sound"), Some(&Value::Bool(false)));
    }
}
