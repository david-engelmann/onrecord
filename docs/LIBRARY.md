# Rust Library Embedding & Downstream Integration

`onrecord` is both a CLI binary and a standalone single-dependency (`sha2`) Rust library crate. Downstream tools (such as `tetlock`, which stores structured pre-action confessions) embed `Store` directly or use the `wasm32`-compatible in-memory API.

## Filesystem Store (`onrecord::Store`)

- `Store::new(RecPath::new("record.jsonl"))`
  - `store.add(request: AddClaim) -> Result<String, StoreError>` (serializes writers under an OS advisory lock)
  - `store.get(claim_id: &Text) -> Result<Value, StoreError>`
  - `store.subject(key: &Text) -> Result<Value, StoreError>`
  - `store.due(as_of: &Text) -> Result<Value, StoreError>`
  - `store.check() -> Result<Vec<Msg>, StoreError>`

## Custom Domain Properties via `AddClaim.extra`

`AddClaim.extra: Vec<(Text, Value)>` attaches custom keys onto stored claim objects. Extra keys are included in Canonical Form 1 ID derivation (`OR-6a`), preserved verbatim in `get`, `subject`, and `due` views, and refused by name (`extra field <key> collides with a claim field`) if they collide with reserved keys.

```rust,ignore
use onrecord::{AddClaim, RecPath, Store, Text, Value};

fn append_confession() -> Result<String, onrecord::StoreError> {
    let store = Store::new(RecPath::new("memory/record.jsonl"));
    let evidence = Value::Array(vec![Value::Object(vec![
        (Text::from_str("source"), Value::Str(Text::from_str("tape"))),
        (Text::from_str("reference"), Value::Str(Text::from_str("session-42"))),
    ])]);

    store.add(AddClaim {
        text: Text::from_str("Migration tested cleanly against staging snapshot"),
        asserter: Text::from_str("tetlock-runner"),
        asserted_at: Text::from_str("2026-01-15T18:00:00Z"),
        evidence,
        supersedes: None,
        subject: Some(Text::from_str("db-migration")),
        due: Some(Text::from_str("2026-01-22")),
        extra: vec![
            (Text::from_str("confidence"), Value::Float(0.85)),
            (Text::from_str("grade_status"), Value::Str(Text::from_str("pending"))),
        ],
    })
}
```

## Pure In-Memory / `wasm32` API

On all targets (including `wasm32-unknown-unknown`), `onrecord` exports pure string helpers sharing the exact validation and digest code:

- `check_str(jsonl: &str) -> Vec<String>`
- `get_from_str(jsonl: &str, claim_id: &str) -> Result<Value, StoreError>`
- `subject_from_str(jsonl: &str, key: &str) -> Result<Value, StoreError>`
- `due_from_str(jsonl: &str, as_of: &str) -> Result<Value, StoreError>`
- `add_to_str(jsonl: &str, request: AddClaim) -> Result<(String, String), StoreError>`
- `inspect_str(jsonl: &str) -> Value`
