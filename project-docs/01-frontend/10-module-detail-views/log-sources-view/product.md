# Product Spec: Log Sources

**Section:** 01-frontend/10-module-detail-views · **Spec:** log-sources-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Which logs Symbiot reads, how busy they are, how lines are decoded, and a summary of logins and sudo use — with a one-click block for brute-force sources.

## Problem
Log Stream can add files and test decoders, but the App had no place for log sources.

## Goals
- Source list with rates
- Add and remove files
- Decoder tester
- Auth summary with block action

## Non-goals
- A full log search engine

## Behavior
1. `log_stream.list_sources` shows journald and files with lines/s, last line time, rate-limited count and decoder.
2. "Add log file" proposes `log_stream.add_file` (optional multiline start pattern); "Remove" proposes `log_stream.remove_file`.
3. The decoder tester sends a pasted line to `log_stream.test_decoder` and shows the fields it extracts; the pasted line is treated as data.
4. An auth summary shows recent SSH logins and failures and sudo use, with top source IPs and "Block this address" (`response.block_ip` through ActionUI).
5. Rate-limited sources show "<n> lines skipped to protect performance".

## Plain-language layer
- "Someone tried 57 passwords on your SSH server from 185.x.x.x in 2 minutes. [Block this address]"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `log_stream.list_sources` | sources |
| `log_stream.add_file` | via ActionUI |
| `log_stream.remove_file` | via ActionUI |
| `log_stream.test_decoder` | tester |
| `response.block_ip` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | file changes, block |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Add a log file` | log_stream.add_file |
| `Test a log decoder` | log_stream.test_decoder |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Panel`, `Button`
- States to design: journald only, sources, tester result, rate limited
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
