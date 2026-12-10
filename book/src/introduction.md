<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/onrecord-lockup-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/onrecord-lockup-light.svg">
    <img src="media/onrecord-lockup-dark.svg" alt="onrecord" width="880">
  </picture>
</p>

# onrecord

Cross-session memory where nothing is stored as a bare fact: every memory is a claim on the record, carrying who asserted it, when, the evidence behind it, and the chain of claims it superseded.

Onrecord is a standalone, single-dependency (`sha2`) append-only claim store in Rust: CLI, embeddable Rust library (`onrecord::Store`), local stdio MCP server (`onrecord mcp`), and zero-server WebAssembly Claim Lab over a JSON lines file (`record.jsonl`).

- **Try it now in your browser**: [Interactive WASM Claim Ledger & Tamper Lab](playground/) (`zero server calls`)
- **Rust API Reference**: [Generated Rustdoc Reference](api/onrecord/index.html)

<p align="center">
  <img src="media/demo.gif" alt="onrecord CLI walkthrough" width="880">
</p>

## Quickstart

From a fresh clone, inspect the shipped conflict ledger or run the walkthrough scripts in `examples/`:

```sh
onrecord subject examples/demo_record.jsonl deploy
onrecord check examples/demo_record.jsonl
```

In a new directory, add and retrieve a claim:

```console
$ onrecord add record.jsonl --text "The staging deploy is broken" --asserter agent-a --at 2026-01-01T09:00:00Z --evidence trace:run-17 --subject deploy --due 2026-02-01
claim-2946b699934e0f6b
$ onrecord get record.jsonl claim-2946b699934e0f6b
```

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/how-it-works-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/how-it-works-light.svg">
    <img src="media/how-it-works-dark.svg" alt="onrecord five-stage architecture" width="900">
  </picture>
</p>
