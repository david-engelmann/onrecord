# Examples

Three committed files under `examples/` demonstrate multi-asserter supersession chains, conflict reporting, and self-auditing:

- [`demo_record.jsonl`](demo_record.jsonl): Append-only ledger containing a two-step supersession chain from `agent-ops` alongside a conflicting live observation from `agent-canary` on subject `deploy`.
- [`demo-subject.sh`](demo-subject.sh): Reproducible POSIX shell script running `onrecord subject examples/demo_record.jsonl deploy` and `onrecord check examples/demo_record.jsonl` via `cargo run --locked`.
- [`demo-subject.out`](demo-subject.out): Exact recorded output of `demo-subject.sh`.

## Run It

From the repository root:

```sh
sh examples/demo-subject.sh
```
