# Mock: `mock-app-client` (fake App/CLI for Agent builders)

**Purpose:** lets Agent sections test the Tool API end-to-end without the App.
**Location:** `tools/mocks/mock-app-client/`

## Must do

1. Connect over the local socket or remote mTLS (with test certs).
2. Commands:
   - `hello` — print handshake
   - `tools` — list tools
   - `call <tool> '<json args>' [--dry-run] [--actor human|operator|copilot]`
   - `plan <file.json>` — submit a plan; print gates
   - `confirm <plan> <step>` / `cancel <plan>`
   - `sub events|alerts|actions [--where '<condition json>']` — print stream
   - `query events --from … --to … --where …`
3. Script mode: run a YAML script of the above and assert results
   (`expect: { ok: true }`, `expect_error: DENIED_BY_PROFILE`) — exit code
   non-zero on any failed expectation. Used in Agent section acceptance tests.
4. Validate every received event/alert against the JSON Schemas generated
   from the contracts; report violations.
