# `app/` — the Symbiot desktop App

Increment 0 step 0 only: the contract types and the **testkit**. No screens, no
Tauri shell, no backend yet.

```
src/contracts/types.ts   types from the frozen JSON contracts (inc-0 subset)
src/testkit/             fake AgentClient/AgentDirectory + fixture loader
src/testkit/*.test.ts    tests, Node's own runner, no framework
```

## Running the tests

```sh
cd app
node --test --experimental-strip-types src/testkit/testkit.test.ts
```

12 tests, no network, no Agent. They read the shared fixtures from
`../tools/fixtures`, so the testkit and `mock-agent` are driven by the same
data.

## Type-checked, as well as run

```sh
npm install        # typescript + @types/node
npm run typecheck  # tsc --noEmit, strict
```

**Clean under `strict`.** Both gates are green: the 12 tests above *execute*
every file, and `tsc --noEmit` *type-checks* them.

Worth keeping the distinction visible, because the two are not the same check
and this project has already been bitten by assuming they are:
`node --experimental-strip-types` **strips** types without checking them, so the
passing tests on their own would have proved nothing about the annotations. And
`app/src-tauri/` on the `spikes/S5` branch was written and **never compiled**,
which is why S5's memory figure had to be re-taken under a different engine.
Running something is not compiling it; compiling it is not type-checking it.

One real inconsistency came out of actually running `tsc`: Node's type stripping
*requires* explicit `.ts` extensions in relative imports, which plain `tsc`
rejects. `allowImportingTsExtensions` (valid only with `noEmit`) reconciles
them, and without the type-check that mismatch would have sat there until
someone tried to build.

## Why the fakes refuse things

The testkit will not fake a capability it does not have. A viewer asking for a
write gets `ROLE_FORBIDDEN`; an owner asking for a write gets `NEEDS_PLAN`,
because the plan lifecycle belongs to a later increment; `queryAlerts`, `plan`,
`confirm` and `cancel` reject with `NOT_FOUND`; and `subscribe("alerts")`
throws. An empty success is what teaches a screen to depend on something that
was never built, so the fakes say no in the contract's own error codes
(`tool-schema.md` §3, `app-agent-protocol.md` §5).

The fixture loader holds the same line: a stream whose `event.sequence` is not
monotonic in delivery order, or a line with no `_t_ms`, is **refused** rather
than replayed, exactly as `mock-agent` refuses it.
