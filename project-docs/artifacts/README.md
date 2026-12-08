# artifacts

Sources of the pages published on claude.ai for this project. The published
pages are private to Ek's account. Open the files here in any browser for a
read-only copy.

| Page | Source here | Published | What it is |
|------|-------------|-----------|------------|
| **Symbiot Test Tracker** | `test-tracker/index.html` | https://claude.ai/artifact/4j8EEhoHhkVuzxc6Xr4WtU | All 925 named tests by section and spec, tagged with where each is built (Inc 0, 1, 2 or a return-queue group), with filters and pass/fail status |
| **Symbiot Architecture Diagrams** | `architecture-diagrams/index.html` | https://claude.ai/artifact/EkuzxNW1DmgChUgFSaFLV9 | The five diagrams: Agent data path, control path, lifecycle, App backend, Operator flow |

Notes:

- **Tracker status lives on claude.ai.** The pass/fail you click is saved
  in the published page's own storage, not in this file. Opened locally,
  the page works but doesn't save.
- **Diagram sources:** `00-foundation/diagrams/*.mmd` (Mermaid, which GitHub
  renders). `architecture-diagrams/images/` has the rendered SVG and PNG
  versions, to use in slides or the README.
- **Keep them in sync.** When specs or increments change, regenerate the
  tracker data from the repo, republish the page, and update the file here
  in the same PR.
