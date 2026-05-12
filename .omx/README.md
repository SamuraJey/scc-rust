# Migrated OMX context for scc-rust

Source repository: `/home/samuraj/Documents/code/scc`
Source prefix before split: `scc-rust/`
Target repository: `/home/samuraj/Documents/code/scc-rust`

Included durable artifacts:

- `context/` — Rust rewrite and language parity context snapshots.
- `interviews/` — deep-interview transcript used to define the rewrite scope.
- `plans/` — PRDs, test specs, and compatibility ledger from the rewrite work.
- `specs/` — clarified Rust rewrite specification.
- `reports/` — static benchmark, language-gap, autopilot, and team-delivery evidence reports.

Excluded transient artifacts:

- `state/`, including team runtime, worker mailboxes, session state, and hook state.
- `logs/`, notify fallback output, tmux hook files, metrics, and generated caches.

Current durable constraints:

- MCP is intentionally out of scope unless the user explicitly reverses that instruction.
- Use sibling `../scc` and its repo-built `./scc` binary as the Go oracle.
- Do not push to a remote without explicit approval.
- Preserve the split history; do not squash.
