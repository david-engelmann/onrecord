<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/onrecord-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/onrecord-lockup-light.svg">
  <img alt="onrecord v0.1.0 lockup" src="docs/media/onrecord-lockup-dark.svg" width="100%">
</picture>

# onrecord

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.svg">
  <img alt="onrecord overview" src="docs/assets/hero.svg" width="100%">
</picture>

Cross-session memory where nothing is stored as a bare fact: every memory is a claim on the record, carrying who asserted it, when, the evidence behind it, and the chain of claims it superseded.

Onrecord is a standalone, single-dependency (`sha2`) append-only claim store in Rust: one CLI binary, a Rust library crate (`onrecord::Store`), a local stdio MCP server (`onrecord mcp`), and a zero-server WebAssembly Claim Lab over a newline-delimited JSON file (`record.jsonl`). Claims are never edited in place, only superseded linearly (`claim-A <- claim-B`), competing live heads on a `subject` surface side-by-side with `"conflict": true`, and `onrecord check` recomputes every position-bound Canonical Form 1 SHA-256 ID from line 0.

[![Crates.io](https://img.shields.io/crates/v/onrecord.svg)](https://crates.io/crates/onrecord) [![docs.rs](https://img.shields.io/docsrs/onrecord)](https://docs.rs/onrecord) [![CI](https://github.com/david-engelmann/onrecord/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/onrecord/actions/workflows/ci.yml) [![Clean Install](https://github.com/david-engelmann/onrecord/actions/workflows/clean-install.yml/badge.svg)](https://github.com/david-engelmann/onrecord/actions/workflows/clean-install.yml) [![Docs](https://github.com/david-engelmann/onrecord/actions/workflows/docs.yml/badge.svg)](https://github.com/david-engelmann/onrecord/actions/workflows/docs.yml) [![Handbook](https://img.shields.io/badge/handbook-mdBook-a78bfa.svg)](https://david-engelmann.github.io/onrecord/) [![WASM Claim Lab](https://img.shields.io/badge/playground-WASM-34d399.svg)](https://david-engelmann.github.io/onrecord/playground/) [![Rust 1.78+](https://img.shields.io/badge/rust-1.78%2B-orange.svg)](Cargo.toml) [![License MIT](https://img.shields.io/badge/license-MIT-blueviolet.svg)](LICENSE)

[Run it](#run-it) | [Claim Lab (WASM)](https://david-engelmann.github.io/onrecord/playground/) | [Install](#install) | [Architecture](#architecture) | [Usage](#usage) | [MCP & Plugins](#mcp-server-and-ai-client-plugins) | [Docs](#docs)

## Live terminal walkthrough and browser Claim Lab

<p align="center">
  <img src="docs/media/demo.gif" alt="onrecord CLI walkthrough: add, supersede, conflict detection, and tamper check" width="900">
</p>

Try the production Rust ledger engine directly in browser memory with zero backend calls on the [live WASM Claim Ledger & Tamper Lab](https://david-engelmann.github.io/onrecord/playground/), featuring five interactive scenarios (`Deploy Conflict`, `Linear Supersession`, `Subject Inheritance OR-8b`, `Due Withdrawal`, and `Tampered Line-1 Attack`), one-click line tampering, fork refusal testing, and live `subject`/`due`/`get` inspection.

## Run it

From a fresh clone, inspect the shipped conflict ledger or run any of the four self-contained walkthroughs in [examples/](examples/):

```sh
git clone https://github.com/david-engelmann/onrecord.git
cd onrecord
sh examples/demo-subject.sh
sh examples/append-readback.sh
```

`examples/demo-subject.sh` queries `examples/demo_record.jsonl`, where `agent-ops` and `agent-canary` hold competing live claims on `deploy`, returning `"conflict": true` with both chains attached ([examples/demo-subject.out](examples/demo-subject.out)), then verifies soundness with `onrecord check`. `examples/append-readback.sh` adds and supersedes a claim in a temp directory, verifies `the record is sound`, mutates line 1 with `sed`, and shows `onrecord check` catching `line 1: id does not match its derivation` with exit `1` ([examples/append-readback.out](examples/append-readback.out)).

Run the interactive `add` and `get` example below in a new, empty directory (because claim IDs bind to 0-based line position, starting in an existing ledger produces different IDs):

```console
$ onrecord add record.jsonl --text "The staging deploy is broken" --asserter agent-a --at 2026-01-01T09:00:00Z --evidence trace:run-17 --subject deploy --due 2026-02-01
claim-2946b699934e0f6b
$ onrecord get record.jsonl claim-2946b699934e0f6b
{
  "claim": {
    "id": "claim-2946b699934e0f6b",
    "text": "The staging deploy is broken",
    "asserter": "agent-a",
    "asserted_at": "2026-01-01T09:00:00Z",
    "evidence": [
      {
        "source": "trace",
        "reference": "run-17"
      }
    ],
    "supersedes": null,
    "subject": "deploy",
    "due": "2026-02-01"
  },
  "chain": [
    {
      "id": "claim-2946b699934e0f6b",
      "text": "The staging deploy is broken",
      "asserter": "agent-a",
      "asserted_at": "2026-01-01T09:00:00Z",
      "evidence": [
        {
          "source": "trace",
          "reference": "run-17"
        }
      ],
      "supersedes": null,
      "subject": "deploy",
      "due": "2026-02-01"
    }
  ]
}
```

## Scope and boundaries

| onrecord does | onrecord does not |
| --- | --- |
| Append claims with asserter, time, evidence and an optional subject and due date | Edit or delete a claim: a change is a new claim that supersedes the old one |
| Keep the whole supersession chain and return it with every claim | Allow a fork: superseding a missing or already superseded claim is refused by name |
| Answer a subject with its live claims, and report a conflict with both receipts | Pick a winner between conflicting claims |
| Recompute every claim id and name each defect by line in `O(N)` | Invent a time: every timestamp is one the caller supplied |
| List live claims due by a date and support `--fail-on-conflict` CI gates | Run as a network server or depend on external databases or embedding APIs |

## Architecture

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg">
  <img alt="onrecord five-stage claim ledger architecture" src="docs/media/how-it-works-dark.svg" width="100%">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/supersession-vs-conflict-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/supersession-vs-conflict-light.svg">
  <img alt="Linear supersession versus fork refusal and subject conflicts" src="docs/media/supersession-vs-conflict-dark.svg" width="100%">
</picture>

Every claim ID (`claim-<16hex>`) is derived from `SHA-256` over Canonical Form 1 bytes of `{"claim": claim_without_id, "position": zero_based_line_index}`. Concurrent `Store::add` callers serialize under an OS advisory file lock (`flock` on Unix, `LockFileEx` on Windows), so two writers never collide on `position`. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/FORMATS.md](docs/FORMATS.md).

## Usage

Superseding is how a belief changes. The replacement names the ID it supersedes, and the entire oldest-first chain remains in the ledger:

```console
$ onrecord add record.jsonl --text "The staging deploy is fixed" --asserter agent-b --at 2026-01-02T09:00:00Z --evidence trace:run-19 --supersedes claim-2946b699934e0f6b --subject deploy
claim-b7d8a8f8fdeebc2d
```

Superseding a claim that does not exist, or one already superseded, is refused by name (`exit 1`). Supersession is always a linear chain, never a fork.

The `due` view lists live heads whose `due` date is on or before `<date>`, ordered by due date and position. When an earlier due claim is superseded by an undated head, the obligation drops off the `due` view while remaining in `chain`:

```console
$ onrecord add record.jsonl --text "The deploy checklist needs a second reader" --asserter agent-a --at 2026-01-03T09:00:00Z --evidence review:checklist-4 --subject deploy --due 2026-01-20
claim-32510ef27c144013
$ onrecord due record.jsonl 2026-02-01
{
  "as_of": "2026-02-01",
  "due": [
    {
      "claim": {
        "id": "claim-32510ef27c144013",
        "text": "The deploy checklist needs a second reader",
        "asserter": "agent-a",
        "asserted_at": "2026-01-03T09:00:00Z",
        "evidence": [
          {
            "source": "review",
            "reference": "checklist-4"
          }
        ],
        "supersedes": null,
        "subject": "deploy",
        "due": "2026-01-20"
      },
      "chain": [
        {
          "id": "claim-32510ef27c144013",
          "text": "The deploy checklist needs a second reader",
          "asserter": "agent-a",
          "asserted_at": "2026-01-03T09:00:00Z",
          "evidence": [
            {
              "source": "review",
              "reference": "checklist-4"
            }
          ],
          "supersedes": null,
          "subject": "deploy",
          "due": "2026-01-20"
        }
      ]
    }
  ]
}
```

Pass `--fail-on-conflict` to `subject` or `due` in CI or agent hooks to exit `1` whenever competing live claims disagree while still printing the full conflict document:

```console
$ onrecord subject --fail-on-conflict examples/demo_record.jsonl deploy
```

`check` audits every line from index `0` against its recorded position-bound ID and names any un-recomputed edit, shifted line, parse error, or fork (use external git signatures or checkpoints when adversarial writers control the storage):

```console
$ onrecord check record.jsonl
the record is sound
```

## MCP server and AI client plugins

`onrecord mcp` runs a zero-dependency JSON-RPC 2.0 stdio MCP server exposing five tools:

- `check_record` (`readOnlyHint: true`): full-file cryptographic and chain soundness audit
- `get_claim` (`readOnlyHint: true`): retrieve one claim with its oldest-first chain
- `query_subject` (`readOnlyHint: true`): return live heads or conflict details for a subject
- `list_due` (`readOnlyHint: true`): list live obligations due on or before `as_of`
- `add_claim` (`readOnlyHint: false`): append one locked, evidence-backed claim

Generate client setup snippets or install the bundled plugin descriptors (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`, `skills/onrecord/SKILL.md`):

```sh
onrecord mcp-config claude-code
onrecord mcp-config codex
onrecord mcp-config cursor
onrecord mcp-config gemini
```

```text
/plugin marketplace add david-engelmann/onrecord
/plugin install onrecord@onrecord
```

## Measured throughput

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/benchmark-chart-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/benchmark-chart-light.svg">
  <img alt="onrecord hosted benchmark profile" src="docs/media/benchmark-chart-dark.svg" width="100%">
</picture>

Measured on hosted `ubuntu-latest` (`Intel Xeon 6975P-C`, `--release`), reproducible via `python3 scripts/bench.py`. Details in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

| Claims in `record.jsonl` | Ledger Size | `onrecord check` | `onrecord subject` | `onrecord due` | `check` Throughput |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `500` | `129.4 KiB` | `8.71 ms` | `10.24 ms` | `10.06 ms` | `57,405 claims/s` |
| `2,000` | `520.1 KiB` | `32.93 ms` | `39.37 ms` | `38.88 ms` | `60,735 claims/s` |
| `5,000` | `1303.5 KiB` | `80.68 ms` | `98.75 ms` | `98.72 ms` | `61,973 claims/s` |

## Where `onrecord` fits in the Retrospective Line

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/retrospective-arc-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/retrospective-arc-light.svg">
  <img alt="Retrospective Line ten-repository architecture" src="docs/media/retrospective-arc-dark.svg" width="100%">
</picture>

## Related repos

Onrecord depends on zero sibling repositories at build or runtime (`sha2` only).

- [flighttape](https://github.com/david-engelmann/flighttape) records single finished agent runs as canonical `1.0` tapes (`flighttape` records the run; `onrecord` remembers across runs).
- [tetlock](https://github.com/david-engelmann/tetlock) consumes `onrecord` directly as a Rust library to record pre-action confessions via `AddClaim.extra` and grade them later.
- [unheard](https://github.com/david-engelmann/unheard) scores standing instructions by observed obedience across runs.
- [bluepencil](https://github.com/david-engelmann/bluepencil) proposes evidence-backed edits to rules files from observed obedience.
- [retroforge](https://github.com/david-engelmann/retroforge) turns multi-session flight tapes into proposed setup hunks.
- [secondtake](https://github.com/david-engelmann/secondtake) compares matched before and after tapes around a setup change.
- [touchstone](https://github.com/david-engelmann/touchstone) tracks proposed setup changes as registered experiments with keep, kill, or rerun verdicts.
- [muda](https://github.com/david-engelmann/muda) meters monthly Git rework back to the commit that caused it.
- [impatient-programming](https://github.com/david-engelmann/impatient-programming) states the ten engineering principles and executable document guard governing the line.

## Install

Onrecord is standalone (`sha2 = "0.10"` only in `[dependencies]`) and compiles natively on Linux (`x86_64`, `aarch64`), macOS (`aarch64`, `x86_64`), Windows (`x86_64`), and `wasm32-unknown-unknown`.

### Build from source

```sh
git clone https://github.com/david-engelmann/onrecord.git
cd onrecord
cargo install --path . --locked
onrecord --version
onrecord completions zsh > ~/.zfunc/_onrecord
```

### Prebuilt binaries, Homebrew & Crates.io

```sh
# Crates.io
cargo install onrecord --locked

# POSIX prebuilt binary (verified against v0.1.0 SHA256SUMS)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/onrecord/v0.1.0/install.sh | sh

# Windows PowerShell
irm https://raw.githubusercontent.com/david-engelmann/onrecord/v0.1.0/install.ps1 | iex

# Homebrew formula (see packaging/homebrew/onrecord.rb)
brew install --formula packaging/homebrew/onrecord.rb
```

Published on [`crates.io`](https://crates.io/crates/onrecord) (`v0.1.0`, OIDC Trusted Publishing enforced) and as [`v0.1.0` GitHub Release](https://github.com/david-engelmann/onrecord/releases/tag/v0.1.0) with `SHA256SUMS` and build provenance attestation. API docs are also hosted on [GitHub Pages](https://david-engelmann.github.io/onrecord/api/onrecord/) and [`docs.rs`](https://docs.rs/crate/onrecord/0.1.0).

## Docs

- [Searchable 12-Page Operator Handbook](https://david-engelmann.github.io/onrecord/) ([docs/README.md](docs/README.md))
- [Live WASM Claim Ledger & Tamper Lab](https://david-engelmann.github.io/onrecord/playground/) ([docs/PLAYGROUND.md](docs/PLAYGROUND.md))
- [Why Onrecord](docs/WHY-ONRECORD.md), problem framing, measured runs, and reproduction commands
- [Operator & Integrator Guide](docs/GUIDE.md) and [Rust Library Embedding](docs/LIBRARY.md)
- [MCP Server & AI Client Plugins](docs/MCP-AND-PLUGINS.md)
- [Technical Architecture](docs/ARCHITECTURE.md) and [Wire Formats & JSON Schemas](docs/FORMATS.md)
- [Ecosystem Comparison](docs/COMPARISON.md), [Performance Benchmarks](docs/PERFORMANCE.md), and [FAQ](docs/FAQ.md)
- [Examples](examples/README.md), [CONTRACT.md](CONTRACT.md), [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md)

## Status

The standalone Rust library (`sha2` as sole runtime dependency), CLI (`add`, `get`, `subject`, `due`, `check`, `completions`, `mcp`, `mcp-config`, `--version`, `--fail-on-conflict`), stdio MCP server, multi-client AI plugin bundles, zero-server WASM Claim Lab, and 12-page handbook are shipped and live at [`v0.1.0`](https://github.com/david-engelmann/onrecord/releases/tag/v0.1.0) and [`crates.io`](https://crates.io/crates/onrecord).

## License

MIT. See [LICENSE](LICENSE).
