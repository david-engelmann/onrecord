# Interactive WASM Claim Lab

Launch the live browser ledger directly from this handbook:

**[Open the Zero-Server WASM Claim Ledger & Tamper Lab](playground/)**

The lab compiles the production `onrecord` Rust crate (`sha2` only, zero OS syscalls) to `wasm32-unknown-unknown` and runs 100% locally in your browser:

1. Switch between five scenarios (`Deploy Conflict`, `Linear Supersession`, `Subject Inheritance OR-8b`, `Due Withdrawal`, and `Tampered Line-1 Attack`).
2. Inspect live vs. superseded claim cards, supersession chains, and `"conflict": true` states.
3. Click **Tamper Line 1** or edit raw JSONL directly to watch `onrecord check` pinpoint `line 1: id does not match its derivation`.
4. Click **Attempt Fork** to trigger a live supersession fork refusal, or append/supersede claims directly from the form.
