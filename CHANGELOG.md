# Changelog

All notable changes to `onrecord` are documented in this file.

The format follows Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

### Added

- Decoupled upstream git dependency (`flighttape`) by embedding standalone `value`, `json`, and `timeparse` modules; `onrecord` now depends solely on `sha2 = "0.10"`, enabling direct `crates.io` publication and `unknown-git = "deny"` in `deny.toml`.
- CLI launch features: `-V` / `--version`, `--fail-on-conflict` on `subject` and `due`, `onrecord completions <bash|zsh|fish|powershell>`, `onrecord mcp` (zero-dependency JSON-RPC 2.0 stdio server with `readOnlyHint` annotations), and `onrecord mcp-config <claude-code|codex|cursor|gemini>`.
- Multi-client AI plugin bundles (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.{json,md}`, `skills/onrecord/SKILL.md`), `CODE_OF_CONDUCT.md`, and Homebrew formula (`packaging/homebrew/onrecord.rb`, `render-formula.sh`).
- Zero-server WebAssembly Claim Ledger & Tamper Lab (`playground/`, `onrecord-playground`), plus pure `wasm32`-compatible in-memory API (`check_str`, `get_from_str`, `subject_from_str`, `due_from_str`, `add_to_str`, `inspect_str`).
- Deterministic visual asset generator (`scripts/media/render_assets.py`) producing brand icon, dual-theme heroes and diagrams, `1280x640` `social-card.png`, and real-binary-captured `docs/media/demo.gif`.
- 12-chapter `mdBook` operator handbook (`book/`), `docs/WHY-ONRECORD.md`, `docs/MCP-AND-PLUGINS.md`, `docs/PLAYGROUND.md`, `docs/LIBRARY.md`, `docs/SECURITY.md`, and runnable examples (`examples/{demo-subject,append-readback,due-followup,refusals}.sh`).
- `cargo-deny`, `wasm32-unknown-unknown`, `rustdoc -D warnings`, asset determinism check, and macOS clean-install smoke tests in CI.

### Changed

- Replaced `O(T^2)` `superseded_by` scan in `load_record_bytes` and `O(S^2)` subject conflict count scan in `due_from_claims` with `HashMap`-backed `O(N)` structures.
- Hardened `acquire_add_lock` to propagate real lock acquisition errors and resolve dangling symlinks consistently in `canonical_lock_key`.

## [0.1.0] - 2026-11-27

### Added

- Append-only JSONL claim store (`onrecord::Store`) and five-subcommand CLI (`add`, `get`, `subject`, `due`, `check`).
- Position-bound `claim-<16hex>` SHA-256 ID derivation over Canonical Form 1 (`value`, `timeparse`, `digest`).
- Linear supersession chains with fork detection, subject inheritance (`OR-8b`), conflict-preserving `subject` and `due` views, OS advisory file locking (`flock` / `LockFileEx`), and full-file `check` auditing.
