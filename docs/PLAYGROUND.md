# Interactive WASM Claim Ledger & Tamper Lab

Try the production Rust `onrecord` validation, `derive_id`, `subject`, `due`, `get`, and `add` engine directly in browser memory with zero backend calls:

- Live deployment: <https://david-engelmann.github.io/onrecord/playground/>
- Source crate: [`playground/`](../playground/) (`onrecord-playground`, compiled to `wasm32-unknown-unknown` via `wasm-pack`)

## What You Can Test

1. **Five built-in scenarios**:
   - **Deploy Conflict (2 Live Heads)**: mirrors `examples/demo_record.jsonl`.
   - **Linear Supersession Chain**: three-step revision chain preserving full history.
   - **Subject Inheritance (OR-8b)**: head without its own `subject` inherits ancestor subjects.
   - **Due Withdrawal & Schedule**: closing a due claim by superseding it with an undated head.
   - **Tampered Line-1 Attack**: live demonstration of `onrecord check` catching a one-word mutation.
2. **One-click actions**:
   - **Tamper Line 1**: modifies line 1 in place without recomputing its SHA-256 ID and immediately surfaces `line 1: id does not match its derivation`.
   - **Attempt Fork**: attempts to supersede an already-superseded claim and shows the named refusal.
   - **Append / Supersede Form**: append new claims live with genuine Canonical Form 1 IDs.
3. **Local build**:

```sh
wasm-pack build playground --target web --out-dir web/pkg --release
python3 -m http.server --directory playground/web 8080
```
