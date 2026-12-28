---
name: qa
description: "Trigger: probar la app, qa, tests, correr pruebas, verificar un cambio, qa script, tauri-pilot. Test Finanzas fast: Rust, frontend and the real app."
license: Apache-2.0
metadata:
  author: "Leoglez10"
  version: "1.0"
---

## Activation Contract

Use to test or verify a change in Finanzas, to write or fix a script in `desktop/qa/`, or to look at the running app.

## Hard Rules

- Never open the real database. Point `FINANZAS_DB` at a scratch file for `cargo` tests and for any app you launch; `run.sh` and `qa.blood` make their own.
- A flaky script is a bug: find the cause. Do not raise waits or rerun until it passes.
- Never enable the `pilot` feature in a release build.
- With another session in this checkout, use a worktree with its own vite (`pnpm exec vite --port 1421`) and `QA_PORT=1421`.

## Decision Gates

| Changed | Run |
|---|---|
| `crates/` | `cargo nextest run --workspace --exclude finanzas-desktop` |
| `desktop/src/lib` | `pnpm --dir desktop test` and `pnpm --dir desktop check` |
| `desktop/src-tauri` | `cargo test -p finanzas-desktop` |
| A screen or dialog | its QA scripts: `blood run desktop/qa/qa.blood -- deseos cuentas` |
| Shared UI, or before a release | every QA script: `blood run desktop/qa/qa.blood` (about a minute) |
| Editor drag or speed | `desktop/qa/run.sh desktop/qa/rendimiento.js`, alone |
| Looks | `desktop/qa/shots.sh <out-dir>`, alone |
| Explore by hand | tauri-pilot, below |

## Execution Steps

1. For QA, reuse the vite on :1420 or start `pnpm --dir desktop dev` in the background.
2. Run the narrowest row above, from the repository root. `QA_JOBS=2` runs fewer apps at once.
3. On a failure, run that script alone to see every line: `desktop/qa/run.sh desktop/qa/<name>.js [shot.png]`.
4. For new UI behavior, add `desktop/qa/<name>.js`, modelled on `cuentas.js`: report with `qa_log` `PASS …` / `FAIL …`, always end with `DONE`. `qa.blood` finds it by itself.
5. In scripts, `wait(ms)` is a ceiling: over 200 ms it ends once the app is idle. Pass `real: true` to `qa_sleep` only when time itself is under test. Check results by polling, not after a fixed wait.
6. To drive the app: in `desktop/src-tauri`, `FINANZAS_DB=<scratch>/finanzas.db cargo run --features pilot` (make the data with `cargo run --example demo_db -- <scratch>/finanzas.db`). Then `tauri-pilot snapshot -i`, `click @e8`, `assert url deseos`, `screenshot out.png`.

## Output Contract

Return what ran, counts passed and failed, the failing lines, and anything not run.

## References

- `desktop/qa/run.sh`, `desktop/qa/qa.blood`, `desktop/qa/fixtures/settle.js`
- `README.md`, section Development
