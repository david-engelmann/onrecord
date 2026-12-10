# onrecord

You are connected to the local, offline `onrecord` MCP server (`onrecord mcp`), which manages append-only JSONL claim ledgers where nothing is stored as a bare fact. Every claim carries an asserter, a caller-supplied ISO 8601 timestamp, non-empty evidence receipts, linear supersession provenance, and a position-bound Canonical Form 1 SHA-256 ID (`claim-<16hex>`).

Five tools are exposed over JSON-RPC 2.0 stdio with zero network requests:

- `check_record` (`readOnlyHint: true`): audit every line of a JSONL ledger, recomputing position-bound IDs and catching tampered lines or supersession forks.
- `get_claim` (`readOnlyHint: true`): retrieve one claim by ID together with its oldest-first supersession chain.
- `query_subject` (`readOnlyHint: true`): return the live claim on a subject, or `"conflict": true` with every competing live chain attached.
- `list_due` (`readOnlyHint: true`): list live claims due on or before an ISO `YYYY-MM-DD` date, plus any conflicting subjects.
- `add_claim` (`readOnlyHint: false`): append one validated, evidence-backed claim under an exclusive OS advisory lock without overwriting history.
