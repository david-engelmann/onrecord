//! Zero-dependency JSON-RPC 2.0 Model Context Protocol (MCP) stdio server
//! for `onrecord mcp`.
//!
//! Reads one JSON-RPC message per line from stdin (bounded at 1 MiB) and
//! writes compact canonical JSON responses on stdout.

use std::io::{BufRead, Read, Write};

use crate::emit::{dumps_line, Mode};
use crate::json::parse;
use crate::store::{field, AddClaim, RecPath, Store};
use crate::value::{Text, Value};

/// Maximum bytes accepted for one JSON-RPC input line (1 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const SUPPORTED_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-11-25";

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (Text::from_str(k), v))
            .collect(),
    )
}

fn txt(s: &str) -> Value {
    Value::Str(Text::from_str(s))
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    obj(vec![
        ("jsonrpc", txt("2.0")),
        ("id", id),
        (
            "error",
            obj(vec![
                ("code", Value::Int(code.to_string())),
                ("message", txt(message)),
            ]),
        ),
    ])
}

fn ok_response(id: Value, result: Value) -> Value {
    obj(vec![
        ("jsonrpc", txt("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn valid_id(id: &Value) -> bool {
    match id {
        Value::Str(s) => s.as_str().is_some(),
        Value::Int(_) => true,
        Value::Float(n) => n.is_finite(),
        _ => false,
    }
}

fn tool_result(structured: Value, is_error: bool) -> Value {
    let text = dumps_line(&structured, Mode::Strict)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    obj(vec![
        (
            "content",
            Value::Array(vec![obj(vec![("type", txt("text")), ("text", txt(&text))])]),
        ),
        ("structuredContent", structured),
        ("isError", Value::Bool(is_error)),
    ])
}

fn tool_error(message: &str) -> Value {
    obj(vec![
        (
            "content",
            Value::Array(vec![obj(vec![
                ("type", txt("text")),
                ("text", txt(message)),
            ])]),
        ),
        ("isError", Value::Bool(true)),
    ])
}

fn tool_definitions() -> Value {
    let schema_obj = |props: Vec<(&str, Value)>, required: Vec<&str>| -> Value {
        obj(vec![
            ("type", txt("object")),
            ("properties", obj(props)),
            (
                "required",
                Value::Array(required.into_iter().map(txt).collect()),
            ),
            ("additionalProperties", Value::Bool(false)),
        ])
    };
    let str_prop =
        |desc: &str| -> Value { obj(vec![("type", txt("string")), ("description", txt(desc))]) };
    let bool_prop =
        |desc: &str| -> Value { obj(vec![("type", txt("boolean")), ("description", txt(desc))]) };
    let evidence_prop = obj(vec![
        ("type", txt("array")),
        ("minItems", Value::Int("1".to_string())),
        (
            "description",
            txt("Non-empty list of evidence objects ({source, reference}) or 'source:reference' strings"),
        ),
    ]);
    let annotations = |read_only: bool, idempotent: bool| -> Value {
        obj(vec![
            ("readOnlyHint", Value::Bool(read_only)),
            ("destructiveHint", Value::Bool(false)),
            ("idempotentHint", Value::Bool(idempotent)),
            ("openWorldHint", Value::Bool(false)),
        ])
    };

    Value::Array(vec![
        obj(vec![
            ("name", txt("check_record")),
            (
                "description",
                txt("Audit every line of a JSONL claim record, recomputing position-bound Canonical Form 1 IDs and verifying linear supersession integrity."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![("record_path", str_prop("Path to the JSONL claim record"))],
                    vec!["record_path"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        obj(vec![
            ("name", txt("get_claim")),
            (
                "description",
                txt("Retrieve a single claim by ID together with its full oldest-first supersession chain."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("record_path", str_prop("Path to the JSONL claim record")),
                        ("claim_id", str_prop("Claim identifier (claim-<16hex>)")),
                    ],
                    vec!["record_path", "claim_id"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        obj(vec![
            ("name", txt("query_subject")),
            (
                "description",
                txt("Query all live claims answering a subject key, returning either a single retrieval or an explicit conflict object with all competing live chains."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("record_path", str_prop("Path to the JSONL claim record")),
                        ("subject", str_prop("Subject key to query")),
                        (
                            "fail_on_conflict",
                            bool_prop("If true, mark tool output as an error when unresolved subject conflicts exist"),
                        ),
                    ],
                    vec!["record_path", "subject"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        obj(vec![
            ("name", txt("list_due")),
            (
                "description",
                txt("List live claims whose due date is on or before an ISO YYYY-MM-DD date, plus any conflicting subjects."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("record_path", str_prop("Path to the JSONL claim record")),
                        ("as_of", str_prop("Cutoff calendar date in YYYY-MM-DD form")),
                        (
                            "fail_on_conflict",
                            bool_prop("If true, mark tool output as an error when due conflicts exist"),
                        ),
                    ],
                    vec!["record_path", "as_of"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        obj(vec![
            ("name", txt("add_claim")),
            (
                "description",
                txt("Append one attributed, timestamped, evidence-backed claim to a JSONL record under an exclusive OS advisory lock."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("record_path", str_prop("Path to the JSONL claim record")),
                        ("text", str_prop("Claim assertion text")),
                        ("asserter", str_prop("Asserter agent, tool, or operator name")),
                        ("asserted_at", str_prop("Caller-supplied ISO 8601 timestamp")),
                        ("evidence", evidence_prop),
                        ("supersedes", str_prop("Optional existing live claim ID to supersede")),
                        ("subject", str_prop("Optional subject key")),
                        ("due", str_prop("Optional due date in YYYY-MM-DD form")),
                    ],
                    vec!["record_path", "text", "asserter", "asserted_at", "evidence"],
                ),
            ),
            ("annotations", annotations(false, false)),
        ]),
    ])
}

fn require_str(obj_pairs: &[(Text, Value)], key: &str) -> Result<String, (i64, String)> {
    let val = obj_pairs
        .iter()
        .find(|(k, _)| k == &key)
        .map(|(_, v)| v)
        .ok_or_else(|| (INVALID_PARAMS, format!("missing required argument {key}")))?;
    match val {
        Value::Str(t) => t
            .as_str()
            .ok_or_else(|| (INVALID_PARAMS, format!("argument {key} is not valid UTF-8"))),
        _ => Err((INVALID_PARAMS, format!("argument {key} must be a string"))),
    }
}

fn optional_str(obj_pairs: &[(Text, Value)], key: &str) -> Result<Option<String>, (i64, String)> {
    let Some((_, val)) = obj_pairs.iter().find(|(k, _)| k == &key) else {
        return Ok(None);
    };
    match val {
        Value::Null => Ok(None),
        Value::Str(t) => t
            .as_str()
            .map(Some)
            .ok_or_else(|| (INVALID_PARAMS, format!("argument {key} is not valid UTF-8"))),
        _ => Err((
            INVALID_PARAMS,
            format!("argument {key} must be a string or null"),
        )),
    }
}

fn optional_bool(obj_pairs: &[(Text, Value)], key: &str) -> Result<bool, (i64, String)> {
    let Some((_, val)) = obj_pairs.iter().find(|(k, _)| k == &key) else {
        return Ok(false);
    };
    match val {
        Value::Bool(b) => Ok(*b),
        _ => Err((INVALID_PARAMS, format!("argument {key} must be a boolean"))),
    }
}

fn parse_mcp_evidence(val: &Value) -> Result<Value, String> {
    let Some(items) = val.as_array() else {
        return Err("evidence must be a non-empty array".into());
    };
    if items.is_empty() {
        return Err("evidence must hold at least one item".into());
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Value::Object(_) => out.push(item.clone()),
            Value::Str(t) => {
                let s = t
                    .as_str()
                    .ok_or_else(|| "evidence item is not valid UTF-8".to_string())?;
                let Some((src, ref_part)) = s.split_once(':') else {
                    return Err(format!("evidence must name a source and a reference, {s}"));
                };
                if src.is_empty() || ref_part.is_empty() {
                    return Err(format!("evidence must name a source and a reference, {s}"));
                }
                out.push(obj(vec![
                    ("source", txt(src)),
                    ("reference", txt(ref_part)),
                ]));
            }
            _ => {
                return Err(
                    "each evidence item must be an object or 'source:reference' string".into(),
                )
            }
        }
    }
    Ok(Value::Array(out))
}

fn call_tool(name: &str, args: &Value) -> Result<Value, (i64, String)> {
    let Some(pairs) = args.as_object() else {
        return Err((INVALID_PARAMS, "tool arguments must be an object".into()));
    };

    match name {
        "check_record" => {
            let record_path = require_str(pairs, "record_path")?;
            let store = Store::new(RecPath::new(&record_path));
            match store.check() {
                Ok(defects) => {
                    let defect_strings: Vec<Value> =
                        defects.iter().map(|m| txt(&m.render_stderr())).collect();
                    let sound = defect_strings.is_empty();
                    let structured = obj(vec![
                        ("sound", Value::Bool(sound)),
                        ("defects", Value::Array(defect_strings)),
                    ]);
                    Ok(tool_result(structured, !sound))
                }
                Err(err) => Ok(tool_error(&err.text())),
            }
        }
        "get_claim" => {
            let record_path = require_str(pairs, "record_path")?;
            let claim_id = require_str(pairs, "claim_id")?;
            let store = Store::new(RecPath::new(&record_path));
            match store.get(&Text::from_str(&claim_id)) {
                Ok(doc) => Ok(tool_result(doc, false)),
                Err(err) => Ok(tool_error(&err.text())),
            }
        }
        "query_subject" => {
            let record_path = require_str(pairs, "record_path")?;
            let subject = require_str(pairs, "subject")?;
            let fail_on_conflict = optional_bool(pairs, "fail_on_conflict")?;
            let store = Store::new(RecPath::new(&record_path));
            match store.subject(&Text::from_str(&subject)) {
                Ok(doc) => {
                    let is_conflict = matches!(field(&doc, "conflict"), Some(Value::Bool(true)));
                    Ok(tool_result(doc, fail_on_conflict && is_conflict))
                }
                Err(err) => Ok(tool_error(&err.text())),
            }
        }
        "list_due" => {
            let record_path = require_str(pairs, "record_path")?;
            let as_of = require_str(pairs, "as_of")?;
            let fail_on_conflict = optional_bool(pairs, "fail_on_conflict")?;
            let store = Store::new(RecPath::new(&record_path));
            match store.due(&Text::from_str(&as_of)) {
                Ok(doc) => {
                    let has_conflicts = matches!(
                        field(&doc, "conflicts"),
                        Some(Value::Array(items)) if !items.is_empty()
                    );
                    Ok(tool_result(doc, fail_on_conflict && has_conflicts))
                }
                Err(err) => Ok(tool_error(&err.text())),
            }
        }
        "add_claim" => {
            let record_path = require_str(pairs, "record_path")?;
            let text = require_str(pairs, "text")?;
            let asserter = require_str(pairs, "asserter")?;
            let asserted_at = require_str(pairs, "asserted_at")?;
            let evidence_raw = pairs
                .iter()
                .find(|(k, _)| k == &"evidence")
                .map(|(_, v)| v)
                .ok_or_else(|| {
                    (
                        INVALID_PARAMS,
                        "missing required argument evidence".to_string(),
                    )
                })?;
            let evidence = match parse_mcp_evidence(evidence_raw) {
                Ok(ev) => ev,
                Err(msg) => return Ok(tool_error(&msg)),
            };
            let supersedes = optional_str(pairs, "supersedes")?.map(|s| Text::from_str(&s));
            let subject = optional_str(pairs, "subject")?.map(|s| Text::from_str(&s));
            let due = optional_str(pairs, "due")?.map(|s| Text::from_str(&s));

            let store = Store::new(RecPath::new(&record_path));
            match store.add(AddClaim {
                text: Text::from_str(&text),
                asserter: Text::from_str(&asserter),
                asserted_at: Text::from_str(&asserted_at),
                evidence,
                supersedes,
                subject,
                due,
                extra: Vec::new(),
            }) {
                Ok(id) => Ok(tool_result(obj(vec![("id", txt(&id))]), false)),
                Err(err) => Ok(tool_error(&err.text())),
            }
        }
        _ => Err((METHOD_NOT_FOUND, format!("unknown tool {name}"))),
    }
}

fn handle_request(req: &Value) -> Option<Value> {
    let Some(pairs) = req.as_object() else {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "request must be a JSON object",
        ));
    };
    let get =
        |k: &str| -> Option<&Value> { pairs.iter().find(|(key, _)| key == &k).map(|(_, v)| v) };
    let id_val = get("id").cloned();
    if let Some(ref id) = id_val {
        if !valid_id(id) {
            return Some(error_response(
                Value::Null,
                INVALID_REQUEST,
                "invalid request id",
            ));
        }
    }
    let Some(Value::Str(version)) = get("jsonrpc") else {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "missing jsonrpc 2.0",
        ));
    };
    if version != &"2.0" {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "jsonrpc must be 2.0",
        ));
    }
    let Some(Value::Str(method_text)) = get("method") else {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "missing method",
        ));
    };
    let Some(method) = method_text.as_str() else {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "method must be valid UTF-8",
        ));
    };

    let id = id_val?;

    match method.as_str() {
        "initialize" => {
            let requested = get("params").and_then(|p| p.as_object()).and_then(|p| {
                p.iter()
                    .find(|(k, _)| k == &"protocolVersion")
                    .and_then(|(_, v)| match v {
                        Value::Str(t) => t.as_str(),
                        _ => None,
                    })
            });
            let chosen = match requested {
                Some(v) if SUPPORTED_VERSIONS.contains(&v.as_str()) => v,
                _ => DEFAULT_PROTOCOL_VERSION.to_string(),
            };
            Some(ok_response(
                id,
                obj(vec![
                    ("protocolVersion", txt(&chosen)),
                    ("capabilities", obj(vec![("tools", obj(vec![]))])),
                    (
                        "serverInfo",
                        obj(vec![
                            ("name", txt("onrecord")),
                            ("version", txt(env!("CARGO_PKG_VERSION"))),
                        ]),
                    ),
                ]),
            ))
        }
        "ping" => Some(ok_response(id, obj(vec![]))),
        "tools/list" => Some(ok_response(id, obj(vec![("tools", tool_definitions())]))),
        "tools/call" => {
            let Some(params) = get("params").and_then(|p| p.as_object()) else {
                return Some(error_response(id, INVALID_PARAMS, "missing params object"));
            };
            let tool_name = params
                .iter()
                .find(|(k, _)| k == &"name")
                .and_then(|(_, v)| match v {
                    Value::Str(t) => t.as_str(),
                    _ => None,
                });
            let Some(name) = tool_name else {
                return Some(error_response(id, INVALID_PARAMS, "missing tool name"));
            };
            let empty_args = obj(vec![]);
            let args = params
                .iter()
                .find(|(k, _)| k == &"arguments")
                .map(|(_, v)| v)
                .unwrap_or(&empty_args);
            match call_tool(&name, args) {
                Ok(result) => Some(ok_response(id, result)),
                Err((code, msg)) => Some(error_response(id, code, &msg)),
            }
        }
        _ => Some(error_response(
            id,
            METHOD_NOT_FOUND,
            &format!("method not found: {method}"),
        )),
    }
}

fn read_bounded_line<R: BufRead>(reader: &mut R) -> std::io::Result<Option<Vec<u8>>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((MAX_MCP_LINE_BYTES + 1) as u64);
    let n = limited.read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_MCP_LINE_BYTES {
        let mut discard = [0u8; 4096];
        while !buf.ends_with(b"\n") {
            let m = reader.read(&mut discard)?;
            if m == 0 {
                break;
            }
            if discard[..m].contains(&b'\n') {
                break;
            }
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "JSON-RPC line exceeded 1 MiB limit",
        ));
    }
    Ok(Some(buf))
}

/// Serve JSON-RPC 2.0 MCP requests over `reader` and `writer` until EOF.
pub fn serve_io<R: BufRead, W: Write>(reader: &mut R, writer: &mut W) -> std::io::Result<()> {
    loop {
        let line_bytes = match read_bounded_line(reader) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(()),
            Err(_) => {
                let err = error_response(
                    Value::Null,
                    INVALID_REQUEST,
                    "JSON-RPC line exceeded 1 MiB limit",
                );
                write_json_line(writer, &err)?;
                continue;
            }
        };
        let Ok(text) = std::str::from_utf8(&line_bytes) else {
            let err = error_response(Value::Null, PARSE_ERROR, "input line is not valid UTF-8");
            write_json_line(writer, &err)?;
            continue;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed = match parse(trimmed) {
            Ok(v) => v,
            Err(_) => {
                let err = error_response(Value::Null, PARSE_ERROR, "parse error");
                write_json_line(writer, &err)?;
                continue;
            }
        };
        if let Some(resp) = handle_request(&parsed) {
            write_json_line(writer, &resp)?;
        }
    }
}

fn write_json_line<W: Write>(writer: &mut W, value: &Value) -> std::io::Result<()> {
    let mut bytes = dumps_line(value, Mode::Strict)
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "cannot emit JSON"))?;
    bytes.push(b'\n');
    writer.write_all(&bytes)?;
    writer.flush()
}

/// Run the stdio MCP server over process stdin and stdout, returning exit code `0` or `1`.
pub fn run_mcp_stdio() -> i32 {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = std::io::BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    match serve_io(&mut reader, &mut writer) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}
