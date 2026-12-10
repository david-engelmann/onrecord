---
name: onrecord
description: Record, supersede, query, audit, and check due obligations in append-only JSONL claim ledgers where every memory carries asserter, caller-supplied timestamp, evidence receipts, and position-bound SHA-256 IDs. Use when preserving cross-session agent memory without silent overwrites, surfacing competing live claims on a subject, or auditing a record for tampering or supersession forks.
---

# onrecord

`onrecord` is an append-only, self-verifying claim store for cross-session agent memory. Claims are never edited or deleted in place: updates append a superseding claim that preserves the full linear chain, competing live claims on the same subject return `"conflict": true` with both receipt chains, and `onrecord check` recomputes every position-bound Canonical Form 1 ID from line 0.

## Requirements

Verify that `onrecord` is installed on `PATH`:

```sh
onrecord --version
```

If missing, install from Crates.io (`cargo install onrecord --locked`), Homebrew (`packaging/homebrew/onrecord.rb`), or `install.sh`.

## Audit a record (`check`)

```sh
onrecord check examples/demo_record.jsonl
```

Exits `0` with `the record is sound`, or exits `1` and prints every line-numbered defect (tampered line, shifted index, unknown target, or supersession fork).

## Query live claims and conflicts (`subject` & `due`)

```sh
onrecord subject examples/demo_record.jsonl deploy
onrecord subject --fail-on-conflict examples/demo_record.jsonl deploy
onrecord due examples/demo_record.jsonl 2026-02-01
```

Pass `--fail-on-conflict` in CI or agent gates to exit `1` whenever competing live claims disagree on a subject.

## Append and supersede claims (`add` & `get`)

```sh
onrecord add record.jsonl \
  --text "Staging deploy v2.4.0 failed health check" \
  --asserter agent-ops \
  --at 2026-01-10T09:00:00Z \
  --evidence trace:run-101 \
  --subject deploy \
  --due 2026-01-15
```

Every `--at` timestamp is caller-supplied (never invented from the wall clock), and `--evidence` is repeatable.

## MCP tools

When running through `onrecord mcp`, five tools are exposed over JSON-RPC 2.0 stdio:

- `check_record` (`readOnlyHint: true`): full-file cryptographic and chain soundness audit.
- `get_claim` (`readOnlyHint: true`): retrieve one claim with its oldest-first chain.
- `query_subject` (`readOnlyHint: true`): inspect live heads or conflicts on a subject.
- `list_due` (`readOnlyHint: true`): list live heads due on or before `as_of`.
- `add_claim` (`readOnlyHint: false`): append one locked, validated claim.
