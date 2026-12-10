# Why Onrecord

See also [examples/](https://github.com/david-engelmann/onrecord/tree/main/examples) for every committed runnable script and captured `.out` transcript referenced below.

## The problem

An agent that remembers things across sessions usually stores them as bare facts. A note says the staging deploy is broken, and a later session reads it as true. Nothing records who said it, when, or on what evidence. When the fact changes, the note is overwritten and the earlier belief disappears, or a second note sits beside it and the agent holds two answers with no way to tell which replaced which. When two agents disagree, the last write wins in silence.

## Why it matters now

An agent that keeps memory across sessions, or several agents working on the same systems, reads memory written in earlier runs by agents it cannot ask for clarification. Memory that keeps its receipts lets a later reader decide how far to trust it; memory that drops receipts forces blind faith.

## The mechanism

- **Every memory is a claim**: carries `text`, `asserter`, caller-supplied ISO 8601 `asserted_at`, and non-empty `evidence` receipts, with optional `subject` and `due` date.
- **Append-only with linear supersession**: claims are never edited. Updates append a superseding claim naming the replaced ID, preserving the oldest-first chain. Attempting to fork a chain is refused by name.
- **Conflicts are preserved**: when two independent live chains answer the same `subject`, `subject` returns `"conflict": true` with both chains attached (`--fail-on-conflict` exits `1` for CI gates).
- **Cryptographic integrity check**: every `claim-<16hex>` ID hashes Canonical Form 1 of `{claim, position}`. `onrecord check` recomputes every line from index `0` and catches any un-recomputed edit, mid-file insertion/deletion, parse corruption, or fork (use external git signatures or checkpoints to protect against trailing truncation or recomputed IDs).
