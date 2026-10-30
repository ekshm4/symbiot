# Tech Stack

Choices marked **(proposed)** follow a Proposed decision in `decisions-log.md`
and may change before build starts. Versions are minimums; the section's
`tech.md` pins exact versions.

## Symbiot Agent (`symbiotd`, `symbiot` CLI)

| Area | Choice |
|------|--------|
| Language | Rust, stable toolchain, edition 2021 |
| Async runtime | `tokio` |
| eBPF | `aya` (CO-RE, BTF required) + `aya-log` |
| Serialization | `serde`, `serde_json`; config in TOML (`toml`) |
| Storage | SQLite via `rusqlite` with SQLCipher (encrypted) **(proposed)** |
| IPC (local) | Unix domain socket, JSON-RPC 2.0, newline-delimited |
| IPC (remote) | TCP + mTLS via `rustls` **(proposed)** |
| Rules | YAML (`serde_yaml`), own evaluator |
| GeoIP | local MaxMind-format DB (`maxminddb` crate); DB file supplied by user or bundled free DB |
| ML | isolation forest implemented in Rust (crate chosen in `11-ml-engine` tech spec) |
| Logging | `tracing` |
| CLI | `clap` |
| Packaging | `.deb`, `.rpm`, systemd unit |

## Symbiot App

| Area | Choice |
|------|--------|
| Shell | Tauri v2 |
| Frontend | React 18 + TypeScript + Vite |
| State | Zustand, one slice per view (Entity-Handle adaptation) |
| Canvas | React Flow (`@xyflow/react`) |
| Terminal | `xterm.js` in UI, PTY via `portable-pty` in the App's Rust side |
| Globe / maps | `d3-geo` or `three` (chosen in `09-visual-views` tech spec) |
| Charts | lightweight SVG components (no heavy chart framework) |
| Secrets | OS keyring via Tauri plugin |
| Fonts | IBM Plex Mono, Space Grotesk (bundled, no network fetch) |
| LLM adapters | own TypeScript adapters per `llm-provider-interface.md` |

## Added in the rebuild

| Area | Choice |
|------|--------|
| Globe | `d3-geo` orthographic on canvas (chosen in `09-visual-views/globe` tech spec) |
| App local data | SQLite via `rusqlite` in the App's Rust side (`02-backend/04-local-app-data`) |
| Coding sandbox | `bubblewrap` (D-019, proposed) |
| Docs diagrams | Mermaid (`00-foundation/diagrams/*.mmd`) |

## Supported platforms (proposed, D-015)

| Item | Minimum |
|------|---------|
| Kernel | Linux 5.15+ with BTF (`/sys/kernel/btf/vmlinux`) |
| Distros | Ubuntu 22.04+, Debian 12+, Fedora 39+, Arch (rolling) |
| Arch | x86_64, aarch64 (Raspberry Pi 4/5 on 64-bit OS) |
| App desktop | X11 and Wayland (GNOME, KDE) |

## Explicitly not used

- Electron (too heavy, D-003)
- Forking Warp (license + size, D-002)
- Any Wazuh code or content (clean-room, D-007)
- `localStorage`-style browser storage for anything important (use Tauri + keyring)
