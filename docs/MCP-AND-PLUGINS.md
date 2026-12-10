# MCP Server and AI Client Plugins

`onrecord mcp` exposes the local claim store over JSON-RPC 2.0 stdio with zero extra dependencies and zero network calls.

## Tools

| Tool | Read-Only | Purpose | Required Arguments |
| :--- | :--- | :--- | :--- |
| `check_record` | Yes (`readOnlyHint: true`) | Audit every line and recompute all SHA-256 IDs | `record_path` |
| `get_claim` | Yes (`readOnlyHint: true`) | Retrieve one claim and its oldest-first chain | `record_path`, `claim_id` |
| `query_subject` | Yes (`readOnlyHint: true`) | Return live heads or explicit conflict object | `record_path`, `subject` (optional `fail_on_conflict`) |
| `list_due` | Yes (`readOnlyHint: true`) | List live claims due on or before `as_of` | `record_path`, `as_of` (optional `fail_on_conflict`) |
| `add_claim` | No (`readOnlyHint: false`) | Append one locked, evidence-backed claim | `record_path`, `text`, `asserter`, `asserted_at`, `evidence` |

## Client Configuration Snippets

```sh
onrecord mcp-config claude-code
onrecord mcp-config codex
onrecord mcp-config cursor
onrecord mcp-config gemini
```

## Plugin Bundles

The repository includes ready-to-install client manifests and skills:

- **Claude Code**: `.claude-plugin/plugin.json` and `.claude-plugin/marketplace.json`
  - Register and install with `/plugin marketplace add david-engelmann/onrecord` then `/plugin install onrecord@onrecord`
- **Codex**: `.codex-plugin/plugin.json`
- **Cursor**: `.cursor-plugin/plugin.json`
- **Gemini CLI**: `gemini-extension.json` and `gemini-extension.md`
- **Shared Agent Skill**: `skills/onrecord/SKILL.md`
