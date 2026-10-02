# Symbiot (code)

Code for Symbiot: the `symbiotd` Agent (Rust) and the Tauri App.
Plans, specs, contracts and prompts live in `../symbiot-docs` — that repo is
the source of truth.

## Status

No increment is active yet (`symbiot-docs/20-increments/README.md`). Until
the validation gate passes, only feasibility spikes are built, under
`spikes/S<n>/`, each on its own `spikes/S<n>` branch. Spike code is thrown
away and never merged into product code; the result lives in
`spikes/S<n>/RESULT.md` and in `symbiot-docs/10-discovery/FEASIBILITY-SPIKES.md` §3.

The product layout (`app/`, `crates/`, `tools/`, `packaging/`,
`integration/`, `ci/`) is created by increment 0, following each section's
`SECTION.md` "Owns" paths.
