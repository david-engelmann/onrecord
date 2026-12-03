# Examples

Nine committed files under `examples/` demonstrate multi-asserter supersession chains, conflict reporting, and self-auditing:

- [`demo_record.jsonl`](demo_record.jsonl): Append-only ledger containing a two-step supersession chain from `agent-ops` alongside a conflicting live observation from `agent-canary` on subject `deploy`.
- [`demo-subject.sh`](demo-subject.sh): Reproducible POSIX shell script running `onrecord subject examples/demo_record.jsonl deploy` and `onrecord check examples/demo_record.jsonl` via `cargo run --locked`.
- [`demo-subject.out`](demo-subject.out): Exact recorded output of `demo-subject.sh`.
- [`append-readback.sh`](append-readback.sh): POSIX shell script that, in a temporary directory, adds a claim, supersedes it, reads the two-claim chain back with `get` and `subject`, runs `check` (sound, exit 0), then edits the first line's text and runs `check` again, which names line 1 and exits 1.
- [`append-readback.out`](append-readback.out): Exact recorded output of `append-readback.sh`.
- [`refusals.sh`](refusals.sh): POSIX shell script that, in a temporary directory, adds a claim and supersedes it, then shows three appends refused with exit 1: a second supersession of the same claim, a claim with no evidence, and a timestamp that is not ISO 8601. The record keeps its two lines and `check` reports it sound.
- [`refusals.out`](refusals.out): Exact recorded output of `refusals.sh`.
- [`due-followup.sh`](due-followup.sh): POSIX shell script that, in a temporary directory, records two claims with due dates, lists what is due by 2026-02-15, closes one by superseding it with its outcome, and lists again.
- [`due-followup.out`](due-followup.out): Exact recorded output of `due-followup.sh`.

## Run It

From the repository root:

```sh
sh examples/demo-subject.sh
sh examples/append-readback.sh
sh examples/refusals.sh
sh examples/due-followup.sh
```
