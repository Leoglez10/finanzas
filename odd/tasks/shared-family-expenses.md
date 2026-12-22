# Shared family expenses
Objective: separate who pays an expense from whose expense it is. Branch `feat/shared-family-expenses` (from `fix/category-menu`), delivery `ask-on-risk`.
Tests: `cargo test --workspace`, `npm test` and `npm run check` in `desktop/`.

## Specs
- S1 Family payer with a cash option ("pagador familiar con opción de efectivo").
- S2 Fixed-amount split between you and other family members ("reparto por montos fijos"). What is not split belongs to the payer. Only for expenses a family member pays; nobody owes anybody.
- S3 Category for your part.
- S4 "Cubierto por Mamá" label in Suscripciones and Reportes. Reportes shows both what your life costs and what leaves your pocket.
- S5 Recorded charges copy the subscription's split and category. Account balances never change.
- S6 Schema migration v15; tests prove existing data keeps its meaning.
- S7 MCP tools can write and read all of the above. Omitting the split on an edit keeps it.
- Out of scope: percentages, automatic rules, splitting expenses paid with your own money.

## Tasks
- [x] T1 Core and migration (S1-S6), inline
- [x] T2 MCP (S7), inline
- [x] T3 Desktop screens (S1-S4), inline
- [x] T4 Independent verification: Risk item 1 (migration)

## Log
- L1 2026-12-21 "pero es un gasto mio, de hecho son 1100 porque es mio y mi hermano, como podriamos mejorar la app para separar eso?" then, to the proposed first version: "si, implementa la primera version".
- Evidence: `cargo test --workspace` 233 passed; `npm test` 76 passed; svelte-check 0 errors. On a copy of the real database v14 -> v15 rows were identical, integrity ok, and the Gym scenario left balances unchanged.
- Note: version 0.11.1 refuses a v15 database, so the real one must only be opened by a release that includes this.
- Verification found two blockers: `save_schedule` accepted a family subscription and could stop every automatic payment; Reportes did not name who covered the expense. Both fixed, with regression tests. The migration (S6) was clean.
- L2 2026-12-21 "si no hay fallas lanza nueva version"
- Recheck of 03c92f2: both blockers fixed. Released as 0.12.0.
