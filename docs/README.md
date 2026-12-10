# Onrecord Documentation

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/onrecord-lockup-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/onrecord-lockup-light.svg">
    <img src="media/onrecord-lockup-dark.svg" alt="onrecord" width="780">
  </picture>
</p>

Welcome to the documentation suite for `onrecord`, the standalone append-only JSONL claim store for cross-session agent memory where nothing is stored as a bare fact.

## Documentation Index

| Document | Audience | Contents |
| :--- | :--- | :--- |
| [Why Onrecord](WHY-ONRECORD.md) | Engineering leaders & adopters | Problem framing, mechanism, measured runs, and reproducible walkthroughs |
| [Interactive WASM Claim Lab](PLAYGROUND.md) | All users | Zero-server browser ledger & tamper lab (`david-engelmann.github.io/onrecord/playground/`) |
| [Operator & Integrator Guide](GUIDE.md) | Agent & platform engineers | Installation, all CLI commands (`add`, `get`, `subject`, `due`, `check`, `completions`, `mcp`), exit codes |
| [Technical Architecture](ARCHITECTURE.md) | Systems engineers & contributors | Position-bound Canonical Form 1 claim IDs, linear supersession vs subject conflict, locking |
| [Wire Formats & Schemas](FORMATS.md) | Integrators & schema authors | Stored JSONL claim record (`schema/claim.schema.json`), `get`/`subject`/`due` view schemas |
| [Rust Library Embedding](LIBRARY.md) | Rust developers | `onrecord::Store`, `AddClaim.extra` (`tetlock`), and pure in-memory/`wasm32` functions |
| [MCP Server & AI Plugins](MCP-AND-PLUGINS.md) | Agent & IDE operators | `onrecord mcp` stdio tools, `mcp-config`, Claude Code/Codex/Cursor/Gemini plugins |
| [Ecosystem Comparison](COMPARISON.md) | Architects & researchers | How `onrecord` differs from vector RAG memory, mutable KV stores, and `flighttape` |
| [Performance & Scale](PERFORMANCE.md) | Infrastructure teams | Measured benchmarks up to `5,000` claims (`57,405` claims/s at 500 claims, `61,973` at 5,000) |
| [Security, Privacy & Terms](SECURITY.md) | Security teams | Parser bounds, locking model, zero-telemetry guarantee, private reporting |
| [Frequently Asked Questions](FAQ.md) | All users | Why forks are refused, how conflicts work, multi-writer locking, timestamp rules |

## Machine-Readable Contracts & Examples

- **Schemas**: [`../schema/claim.schema.json`](../schema/claim.schema.json), [`../schema/views.schema.json`](../schema/views.schema.json)
- **Runnable Examples**: [`../examples/README.md`](../examples/README.md) (`demo_record.jsonl`, `demo-subject.sh`, `append-readback.sh`, `refusals.sh`, `due-followup.sh`)
- **Installers, Homebrew, Manpage & Benchmark**: [`../install.sh`](../install.sh), [`../install.ps1`](../install.ps1), [`../packaging/homebrew/onrecord.rb`](../packaging/homebrew/onrecord.rb), [`../man/onrecord.1`](../man/onrecord.1), [`../scripts/bench.py`](../scripts/bench.py)
