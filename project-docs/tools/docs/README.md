# tools/docs

Scripts that keep the documentation set consistent. Run them from the repo
root. They need Python 3 and nothing else.

| Script | What it does | When |
|--------|--------------|------|
| `check_docs.py` | Checks paths, behaviors vs tests, decision IDs, section lists, fixtures, that every behavior is placed exactly once in `20-increments/`, and prompt headers. Exit 0 = clean. | after every change; CI runs it (`.github/workflows/docs-check.yml`) |
| `toolcov.py` | Maps every Agent tool to the App specs that call it → `toolcov.json` | before `gen_docs.py` when tools or screens change |
| `gen_docs.py` | Regenerates `README.md`, `COVERAGE.md`, `DECISIONS-NEEDED.md` and the group READMEs from the tree, `20-increments/` and `maps.json` | after specs, decisions or increments change |
| `planned-paths.txt` | Paths referenced on purpose before they exist | edit when a planned file is created |
| `maps.json` | Old → new path maps from the 2026-09 rebuild (`COVERAGE.md` §1–3) | read-only history |
| `archive/` | Pass A one-off generator for `20-increments/` | **don't re-run**: the increment files are now edited by hand |

```
python3 tools/docs/toolcov.py && python3 tools/docs/gen_docs.py && python3 tools/docs/check_docs.py
```
