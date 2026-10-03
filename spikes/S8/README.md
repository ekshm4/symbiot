# S8 — a local model for the "Explain" sentence

Throwaway feasibility code. See `RESULT.md` for the answer.

- `s8.py` — the whole spike: the two alert fixtures (built from
  `mocks/fixtures.md`, since `tools/fixtures/` does not exist), D-068's
  `constrained` / `prompted` / `none` strategies plus the deterministic template
  baseline, validate-repair-degrade, and **mechanical scoring against
  `00-foundation/plain-language-guide.md`** rather than my opinion.
- `logs/` — `matrix-s8.txt` (every sentence produced, with the reason for each
  deduction), `s8-results.json`, `environment.txt`.

```sh
python3 s8.py --binary ~/.local/llamacpp/llama-b11379/llama-cli \
  --models <0.5B>.gguf,<1B>.gguf --threads 4 --out logs/s8-results.json
```

Runtime is llama.cpp's prebuilt `ubuntu-x64` bundle — **16.8 MB, no sudo, no
cmake** — chosen over Ollama's ~1.5 GB bundle for this machine. Models are
Q4_K_M at 0.5B and 1B to fit ~4 GB of RAM with no GPU. The harness drives
`llama-server` over HTTP because this build's `llama-cli` writes a banner and a
spinner to stdout.

Never merged into product code.
