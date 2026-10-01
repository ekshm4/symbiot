# Glossary

| Term | Meaning |
|------|---------|
| **Symbiot** | The whole product: Agent + App. |
| **Symbiot Agent** | Headless Rust daemon, binary `symbiotd`. Runs on each monitored Linux machine. Not an AI. |
| **Symbiot App** | Tauri desktop cockpit. Connects to one or more Agents. |
| **CLI** | The `symbiot` command. Talks to the local Agent through the Tool API. |
| **Copilot** | AI role that **suggests only** (labels, policies, commands, explanations). Never executes. |
| **Operator** | AI role that **acts through tools**, under operator permissions and PLAN → CONFIRM → EXECUTE. |
| **Coding Agent** | AI role inside the App that reads/edits code and runs commands in a workspace. |
| **AI layer** | App section hosting all AI roles, model providers, routing and privacy guard. |
| **Build agent** | An AI coding agent (or human) that implements one section from its docs. |
| **Planning agent** | The agent that writes specs. Only it reads `reference-map.md`. |
| **Module** | A pluggable Agent feature (e.g. File Watch) implementing `module-interface.md`. |
| **Section** | A folder of specs owned by one build agent (e.g. `03-agent/05-detection-modules`). |
| **Spec** | A folder with `product.md` + `tech.md`. |
| **Contract** | A versioned shared interface in `00-foundation/contracts/`. |
| **Event** | One normalized observation (`event-schema.md`). |
| **Alert** | A detection result referring to events (`alert-schema.md`). |
| **Rule** | A declarative matcher producing alerts or label candidates (`rule-format.md`). |
| **Tool** | A named, typed capability callable through the Tool API (`tool-schema.md`). |
| **Tool API** | The one control path into the Agent (`tool-api.md`). |
| **Action / Plan / Step** | A plan is a list of steps; each step is one tool call with risk flags (`action-schema.md`). |
| **Execution profile** | A named permission scope mapping action categories to auto / confirm / denied. |
| **Actor** | Who initiated something: `human`, `copilot`, `operator`, `coding_agent`, `rule`, `module`, `remote_human`, `remote_operator`, `system`. |
| **Capture** | eBPF + device + log collection producing raw observations. |
| **Redaction** | Removing secret values before write/display/model call. |
| **Risk label** | User-facing severity: `FYI`, `WATCH`, `ACT NOW`. |
| **Event label** | Human training label: `normal`, `suspicious`, `anomaly`, `exclude`. |
| **Kill Switch** | Panic mode: block all outbound traffic except an allowlist. |
| **Pairing** | One-time trust setup between an App and a remote Agent. |
| **Project** | A named group of one or more Agents shown in the App (e.g. "this machine", "raspberry pi", "4 VPS"). |
| **Simple / Pro view** | Same UI; Pro shows technical detail expanded by default and denser layout. |
| **Local / Cloud model** | An LLM running on this machine vs. one reached over the internet. |
| **Dry run** | Execute a plan or policy in simulation: report what would happen, change nothing. |
| **Known destination** | One record per remote address this machine talks to, with history and a verdict (`known-destinations-cache`). |
| **Verdict** | `ok` · `watch` · `flagged` for a destination or program; a person may set "not a problem". |
| **Process rollup** | Per-program network summary: connections, destinations, verdict line. |
| **Hop path / route** | Measured country chain toward a destination (opt-in route probing, D-045). |
| **Deep inspection** | Opt-in, per-app TLS interception with a local certificate. |
| **Watched app** | An app whose traffic goes through the local proxy (metadata only unless deep inspection is on). |
| **Deep Inspection Console** | Symbiot's Wireshark-style screens: watched apps, consent, traffic inspector, privacy policies, DoH. |
| **Agent health** | Whether Symbiot itself is intact: tampering, probes, modules, storage, unexpected stops. |
| **Saved command / notebook** | Local-only reusable command or runnable document (D-050). |
| **Palette-only tool** | A tool reachable only through the command palette's generated form, on purpose (D-051). |
| **Frontend / Backend / Agent** | Doc layers: the App's React screens / the App's Rust side / `symbiotd`. |
