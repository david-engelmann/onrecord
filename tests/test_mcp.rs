use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use onrecord::json::parse;
use onrecord::value::Value;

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
        dir.push(format!("onrecord-mcp-test-{name}-{pid}-{nanos}"));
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

fn send_recv(stdin: &mut impl Write, reader: &mut impl BufRead, line: &str) -> Value {
    writeln!(stdin, "{line}").unwrap();
    stdin.flush().unwrap();
    let mut resp = String::new();
    reader.read_line(&mut resp).unwrap();
    parse(resp.trim()).expect("valid JSON-RPC response")
}

#[test]
fn mcp_stdio_round_trip_all_tools_and_annotations() {
    let tmp = TmpDir::new("roundtrip");
    let rec = tmp.path("mcp_record.jsonl");
    let rec_str = rec.to_str().unwrap().replace('\\', "\\\\");

    let mut child = Command::new(bin_path())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());

    // 1. initialize
    let init = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","clientInfo":{"name":"test","version":"1.0"}}}"#,
    );
    let result = init.get("result").unwrap();
    assert_eq!(
        result.get("serverInfo").unwrap().get("name"),
        Some(&Value::Str(onrecord::Text::from_str("onrecord")))
    );

    // 2. notification produces no response, ping follows cleanly
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
    )
    .unwrap();
    let ping = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
    );
    assert!(ping.get("result").is_some());

    // 3. tools/list verifies 5 tools and readOnlyHint annotations
    let list = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#,
    );
    let tools = list
        .get("result")
        .unwrap()
        .get("tools")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(tools.len(), 5);
    for tool in tools {
        let name = tool.get("name").unwrap();
        let ro = tool
            .get("annotations")
            .unwrap()
            .get("readOnlyHint")
            .unwrap();
        if name == &Value::Str(onrecord::Text::from_str("add_claim")) {
            assert_eq!(ro, &Value::Bool(false));
        } else {
            assert_eq!(ro, &Value::Bool(true));
        }
    }

    // 4. add_claim creates the record and returns id
    let add1_req = format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"add_claim","arguments":{{"record_path":"{rec_str}","text":"Staging passed","asserter":"agent-a","asserted_at":"2026-01-01T09:00:00Z","evidence":["trace:run-1"],"subject":"deploy","due":"2026-02-01"}}}}}}"#
    );
    let add1 = send_recv(&mut stdin, &mut reader, &add1_req);
    let add1_res = add1.get("result").unwrap();
    assert_eq!(add1_res.get("isError"), Some(&Value::Bool(false)));
    let id1 = match add1_res
        .get("structuredContent")
        .unwrap()
        .get("id")
        .unwrap()
    {
        Value::Str(t) => t.as_str().unwrap(),
        _ => panic!("expected id"),
    };

    // 5. check_record confirms sound
    let chk_req = format!(
        r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"check_record","arguments":{{"record_path":"{rec_str}"}}}}}}"#
    );
    let chk = send_recv(&mut stdin, &mut reader, &chk_req);
    assert_eq!(
        chk.get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap()
            .get("sound"),
        Some(&Value::Bool(true))
    );

    // 6. get_claim returns claim + chain
    let get_req = format!(
        r#"{{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{{"name":"get_claim","arguments":{{"record_path":"{rec_str}","claim_id":"{id1}"}}}}}}"#
    );
    let got = send_recv(&mut stdin, &mut reader, &get_req);
    assert_eq!(
        got.get("result").unwrap().get("isError"),
        Some(&Value::Bool(false))
    );

    // 7. add competing claim and query_subject with fail_on_conflict
    let add2_req = format!(
        r#"{{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{{"name":"add_claim","arguments":{{"record_path":"{rec_str}","text":"Staging 502 spike","asserter":"agent-b","asserted_at":"2026-01-01T10:00:00Z","evidence":[{{"source":"metric","reference":"p-9"}}],"subject":"deploy","due":"2026-02-02"}}}}}}"#
    );
    let _ = send_recv(&mut stdin, &mut reader, &add2_req);

    let subj_req = format!(
        r#"{{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{{"name":"query_subject","arguments":{{"record_path":"{rec_str}","subject":"deploy","fail_on_conflict":true}}}}}}"#
    );
    let subj = send_recv(&mut stdin, &mut reader, &subj_req);
    let subj_res = subj.get("result").unwrap();
    assert_eq!(subj_res.get("isError"), Some(&Value::Bool(true)));
    assert_eq!(
        subj_res.get("structuredContent").unwrap().get("conflict"),
        Some(&Value::Bool(true))
    );

    // 8. list_due lists both due claims + conflicts
    let due_req = format!(
        r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"list_due","arguments":{{"record_path":"{rec_str}","as_of":"2026-02-15"}}}}}}"#
    );
    let due = send_recv(&mut stdin, &mut reader, &due_req);
    assert_eq!(
        due.get("result").unwrap().get("isError"),
        Some(&Value::Bool(false))
    );

    // 9. parse error returns -32700
    let bad = send_recv(&mut stdin, &mut reader, "{not-json");
    assert_eq!(
        bad.get("error").unwrap().get("code"),
        Some(&Value::Int("-32700".into()))
    );

    // 10. lone-surrogate id is rejected cleanly without dropping the stdio session
    let bad_id = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":"\ud800","method":"ping"}"#,
    );
    assert_eq!(
        bad_id.get("error").unwrap().get("code"),
        Some(&Value::Int("-32600".into()))
    );
    let alive = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":10,"method":"ping"}"#,
    );
    assert!(alive.get("result").is_some());

    drop(stdin);
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(0));
}
