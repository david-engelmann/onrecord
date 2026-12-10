# Security, Privacy & Terms

## Security Model

- `onrecord check` recomputes every claim's Canonical Form 1 SHA-256 prefix against its 0-based line position and enforces strict container nesting caps (`9,994` total / `9,991` objects) and integer digit bounds (`4,300` digits) to prevent untrusted `.jsonl` files from exhausting stack or CPU budgets.
- `onrecord add` serializes concurrent writers using an in-process mutex plus an OS advisory file lock (`flock` on Unix, `LockFileEx` on Windows).
- Claim IDs verify structural integrity against accidental corruption or line tampering, not adversarial origin authenticity; sign record snapshots externally when untrusted actors have write access to storage.
- Report vulnerabilities privately via [GitHub Security Advisories](https://github.com/david-engelmann/onrecord/security/advisories/new).

## Privacy Notice

`onrecord` executes 100% locally and offline. The CLI, library, stdio MCP server, and WebAssembly Claim Lab make zero network requests, collect zero telemetry, and transmit zero claim contents or file paths to any external service.

## Terms of Use

`onrecord` is licensed under the [MIT License](https://github.com/david-engelmann/onrecord/blob/main/LICENSE) and provided as-is without warranty.
