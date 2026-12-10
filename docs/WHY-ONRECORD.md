# Why onrecord

This page covers the problem onrecord solves, why it matters now, how it works, and what it does on real runs. Every number below comes from a command shown on this page, and the output each example quotes is committed in [examples/](../examples/).

## The problem

An agent that remembers things across sessions usually stores them as bare facts. A note says the staging deploy is broken, and a later session reads it as true. Nothing records who said it, when, or on what evidence. When the fact changes, the note is overwritten and the earlier belief disappears, or a second note sits beside it and the agent holds two answers with no way to tell which replaced which. When two agents disagree, the last write wins in silence.

The result is a memory nobody can audit. A later session cannot inspect or argue with what an earlier one believed, because the record of the belief is gone.

## Why it matters now

An agent that keeps memory across sessions, or several agents working on the same systems, read memory that was written in some other run. That memory outlives the run that wrote it and is read by agents that cannot ask the writer what it meant. Memory that keeps its receipts lets a later reader decide how far to trust it. Memory that does not keep them can only be taken on faith.

## The mechanism

- **Every memory is a claim.** A claim carries its text, its asserter, a caller supplied ISO 8601 timestamp and at least one piece of evidence, with an optional subject and due date. The store never invents a time.
- **Append only, with supersession.** A claim is never edited. A change is a new claim that names the claim it supersedes, and `get` returns the whole chain, oldest first. Superseding a missing claim or one that is already superseded is refused by name, so a chain cannot fork.
- **Conflicts are reported, not resolved.** When two independent live chains answer the same subject, `subject` returns both with their receipts and marks the answer as a conflict. It does not pick a winner.
- **The record audits itself.** Each claim id is derived from the claim and its position in the file. `check` recomputes every id and names each line that does not match, so a hand edit, an insertion or a reordering is caught.
- **Follow ups are part of the record.** A claim can carry a due date, and `due` lists the live claims due by a given date. Superseding a claim with its outcome takes it off the list.
- **A library and a command line.** The store is a Rust library with a thin command line over one JSON lines file. No server runs.

The details are in [ARCHITECTURE.md](ARCHITECTURE.md) and [FORMATS.md](FORMATS.md).

## Measured results

All runs below were captured from this repository on Dec 3, 2026.

| What was measured | Result | Captured in |
| --- | --- | --- |
| Test suite | 59 tests passed, 0 failed | `cargo test --locked` |
| Append and read back | A claim and its replacement give a chain of two, and the check reports the record sound with exit 0 | [append-readback.out](../examples/append-readback.out) |
| A hand edit to the record | Changing the words of line 1 with sed makes the check report `line 1: id does not match its derivation` and exit 1 | [append-readback.out](../examples/append-readback.out) |
| Refused writes | A forked supersession, a claim with no evidence and a timestamp that is not ISO 8601 are each refused with exit 1. The record keeps its 2 lines and stays sound | [refusals.out](../examples/refusals.out) |
| Follow ups | Of two claims due on 2026-02-01 and 2026-03-01, `due` on 2026-02-15 lists 1. After that claim is superseded by its outcome it lists 0, and on 2026-03-01 it lists the other | [due-followup.out](../examples/due-followup.out) |
| A two agent conflict | `subject deploy` on the committed demo record returns both live chains with `"conflict": true` | [demo-subject.out](../examples/demo-subject.out) |
| Audit speed | `check` over a generated record of 5,000 claims (1303.5 KiB) took between 199.86 ms and 256.47 ms across three runs of `scripts/bench.py`, each the median of 3 timings, on a shared and busy Apple M3 Max laptop with a release build. The hosted runner figures are in [PERFORMANCE.md](PERFORMANCE.md) | `python3 scripts/bench.py --claims 5000 --json` |

## Reproduce

From a clone of this repository, run

```sh
cargo test --locked
sh examples/append-readback.sh
sh examples/refusals.sh
sh examples/due-followup.sh
sh examples/demo-subject.sh
cargo build --release --locked
python3 scripts/bench.py --claims 5000 --json
```

Each example script writes records only inside a temporary directory and should print what the `.out` file beside it holds. Timings depend on the machine and its load.

## Talking points

- Nothing is stored as a bare fact. Every memory says who asserted it, when, and on what evidence.
- Corrections keep history. A superseded claim stays on the record inside the chain of the claim that replaced it.
- Disagreement is visible. Two agents asserting different things about one subject produce a reported conflict, not a silent overwrite.
- The record can be verified by anyone holding the file. One command recomputes every id and names each line that was tampered with.
