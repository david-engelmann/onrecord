<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/lockup-dark.svg">
    <img src="docs/media/lockup-light.svg" alt="onrecord" width="780">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/onrecord/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/onrecord/actions/workflows/ci.yml/badge.svg" alt="ci"></a>
  <a href="https://github.com/david-engelmann/onrecord/actions/workflows/clean-install.yml"><img src="https://github.com/david-engelmann/onrecord/actions/workflows/clean-install.yml/badge.svg" alt="clean-install"></a>
  <a href="https://github.com/david-engelmann/onrecord/actions/workflows/docs.yml"><img src="https://github.com/david-engelmann/onrecord/actions/workflows/docs.yml/badge.svg" alt="docs"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blueviolet.svg" alt="MIT License"></a>
</p>

# onrecord

Cross-session memory where nothing is stored as a bare fact: every memory is a claim on the record, carrying who asserted it, when, the evidence behind it, and the chain of claims it superseded.

Onrecord is an append-only claim store for agent memory. Every memory is stored as a claim with its receipts, who asserted it, when, and the evidence behind it, entry by entry. Claims are never edited, only superseded, and the record keeps the whole chain, so a later session can inspect or argue with what an earlier one believed. The store is a Rust library with a thin command line over a JSON lines file, and its own check recomputes every claim id and names any line that does not belong.

```console
$ onrecord add record.jsonl --text "The staging deploy is broken" --asserter agent-a --at 2026-01-01T09:00:00Z --evidence trace:run-17 --subject deploy --due 2026-02-01
claim-2946b699934e0f6b
$ onrecord check record.jsonl
the record is sound
```

<p align="center">
  <img src="docs/media/money-shot.gif" alt="onrecord subject conflict and self-audit CLI showcase" width="880">
</p>

## Install

### Prebuilt Binary (Linux & macOS)

```console
$ curl -fsSL https://raw.githubusercontent.com/david-engelmann/onrecord/main/install.sh | sh
```

The installer resolves the latest release tag, downloads the archive plus `SHA256SUMS`, and verifies the archive's SHA-256 before installing. No release has been published yet. The first follows the launch release sequence, and until then the source build below is the install route. The binstall metadata in Cargo.toml is a template for that first release, not an install route today.

### Build from Source

```console
$ git clone https://github.com/david-engelmann/onrecord
$ cd onrecord
$ cargo install --path . --locked
```

The build pulls in one more crate from this fleet, flighttape, at a pinned revision in Cargo.toml. Onrecord takes the timestamp grammar behind every asserted_at value and the canonical digest its claim ids rest on from flighttape, so both are defined once in the crate that owns them and never forked into this repo.

The same build gives the library. The crate is named onrecord and other crates in this fleet consume it as a library, tetlock among them.

## Quickstart

From a local checkout of this repository:

Try `subject`, `due`, and `check` immediately against the shipped `examples/demo_record.jsonl` ledger, or create a new ledger from scratch:

```console
$ onrecord subject examples/demo_record.jsonl deploy
$ onrecord check examples/demo_record.jsonl
the record is sound
```

The demo ledger holds two live claims on `deploy` that disagree, so the subject call answers with `"conflict": true` and both claims, each with its supersession chain. The full output of both commands is in [examples/demo-subject.out](examples/demo-subject.out), recorded by [examples/demo-subject.sh](examples/demo-subject.sh).

For the whole loop in one run, [examples/append-readback.sh](examples/append-readback.sh) adds a claim, supersedes it, reads the chain of two back, runs the self audit, then edits one line by hand and shows the audit naming that line and exiting 1. Its recorded output is in [examples/append-readback.out](examples/append-readback.out).

Add a claim and read it back. The add prints the claim id, which the store derives from the claim content and its position in the record.

Run the rest of this section and Usage in a new, empty directory. Because the id depends on position, the same add on a record that already holds a claim prints a different id from the ones shown here.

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

The get view returns the claim with its supersession chain, oldest first. A claim that nothing has superseded is its own chain of one.

## Scope and boundaries

| onrecord does | onrecord does not |
| --- | --- |
| Append claims with asserter, time, evidence and an optional subject and due date | Edit or delete a claim: a change is a new claim that supersedes the old one |
| Keep the whole supersession chain and return it with every claim | Allow a fork: superseding a missing or already superseded claim is refused by name |
| Answer a subject with its live claims, and report a conflict with both receipts | Pick a winner between conflicting claims |
| Recompute every claim id and name each defect by line | Invent a time: every timestamp is one the caller supplied |
| List live claims due by a date | Run as a server: it is a library and a command line over a JSON lines file |

## Related repos

- [flighttape](https://github.com/david-engelmann/flighttape) supplies the timestamp grammar and the canonical value model behind every claim id. Flighttape records the run; onrecord remembers across runs.
- [tetlock](https://github.com/david-engelmann/tetlock) consumes `onrecord` directly as a Rust library to record pre-action confessions and grade them later.
- [unheard](https://github.com/david-engelmann/unheard) scores standing instructions by observed obedience across runs.
- [bluepencil](https://github.com/david-engelmann/bluepencil) proposes evidence-backed edits to rules files from observed obedience.
- [retroforge](https://github.com/david-engelmann/retroforge) turns multi-session flight tapes into proposed setup hunks.
- [secondtake](https://github.com/david-engelmann/secondtake) compares matched before and after tapes around a setup change.
- [touchstone](https://github.com/david-engelmann/touchstone) tracks proposed setup changes as registered experiments with keep, kill, or rerun verdicts.
- [muda](https://github.com/david-engelmann/muda) meters monthly Git rework back to the commit that caused it.
- [impatient-programming](https://github.com/david-engelmann/impatient-programming) states the ten engineering principles and executable document guard governing the line.

## Architecture

<p align="center">
  <img src="docs/media/architecture.svg" alt="onrecord position-bound claim ledger architecture" width="900">
</p>

## Usage

The command line carries five commands. Add appends a claim. Get reads one claim back with its chain. Subject answers a subject key with the live claims on it, and when two live claims conflict on a subject, the conflict itself is the answer, with both receipts attached. Due lists the live claims that have come due by a date. Check recomputes every id in the record and names every defect it finds.

Superseding is how a claim changes. The new claim names the one it replaces, and the chain stays in the record.

```console
$ onrecord add record.jsonl --text "The staging deploy is fixed" --asserter agent-b --at 2026-01-02T09:00:00Z --evidence trace:run-19 --supersedes claim-2946b699934e0f6b --subject deploy
claim-b7d8a8f8fdeebc2d
```

Superseding a claim that does not exist, or one already superseded, is refused by name. Supersession is a chain, never a fork.

The due view answers the live claims whose due dates have arrived by the date given. A claim whose due date passed to a superseding claim no longer answers, because the live head carries no due date.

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

Check is the record's self audit. It walks every line, recomputes each id from the claim and its position, and reports the record sound or names the defects by line.

```console
$ onrecord check record.jsonl
the record is sound
```

The store never invents a time. Every timestamp in a claim is one the caller supplied, and a timestamp the grammar refuses is refused by name at add time. Flighttape records the run and onrecord remembers across runs.

## Performance

<p align="center">
  <img src="docs/media/benchmark-chart.svg" alt="benchmark profile" width="900">
</p>

Measured on hosted `ubuntu-latest` runners (`AMD EPYC 9V74`, `--release`, `599.9 KiB` stripped thin-LTO binary). Details in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

| Claims in `record.jsonl` | Ledger Size | `onrecord check` | `onrecord subject` | `onrecord due` | `check` Throughput |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `500` | `129.4 KiB` | `9.92 ms` | `11.70 ms` | `11.98 ms` | `50,403 claims/s` |
| `2,000` | `520.1 KiB` | `41.13 ms` | `47.76 ms` | `47.94 ms` | `48,626 claims/s` |
| `5,000` | `1303.5 KiB` | `120.92 ms` | `141.45 ms` | `141.13 ms` | `41,350 claims/s` |

## Where `onrecord` Fits in the Retrospective Line

<p align="center">
  <img src="docs/media/retrospective-arc.svg" alt="Retrospective Line ten-repository architecture" width="900">
</p>

## Documentation

- [Documentation Index](docs/README.md) & [Searchable Handbook](https://david-engelmann.github.io/onrecord/)
- [Operator & Integrator Guide](docs/GUIDE.md)
- [Technical Architecture](docs/ARCHITECTURE.md)
- [Wire Formats & JSON Schemas](docs/FORMATS.md)
- [Ecosystem Comparison](docs/COMPARISON.md)
- [Performance Benchmarks](docs/PERFORMANCE.md)
- [Examples](examples/README.md)
- [FAQ](docs/FAQ.md)

## Status

The store library and all five CLI commands (`add`, `get`, `subject`, `due`, and `check`) are complete at their contracted scope in Rust and verified against the Python reference implementation by a differential test harness. No GitHub Release or `crates.io` package has been published yet; `onrecord` publishes after `flighttape` `1.0.0`.

## License

MIT. See the [LICENSE](LICENSE) file.
