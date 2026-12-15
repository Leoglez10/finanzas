# Finanzas: cards, transfers, accounts, loans, investments, family, reports
Branch `feat/cards-tab`, delivery `ask-on-risk` (no push/PR without the user). Runners: `cargo test -p finanzas-core -p finanzas-mcp`, `npm test`, `npm run check`, `npm run build` (desktop).
Never run a dev build against the real database: set `FINANZAS_DB` to a scratch file.

## Specs
- S0 Commit the Tarjetas work; recover the stale-caret fix from the stash ("recuperar el arreglo del stash").
- S1 "Transferencias" between own accounts: one action, not income nor expense; editing or deleting one side keeps both consistent.
- S2 "Editar, cerrar y cambiar tipo de cuenta".
- S3 "Préstamos e inversiones con datos propios": loan = monto original, pagado, tasa, mensualidad, plazo, fecha final, extra-payment saving; investment = aportado, valor actual, ganancia, historial, gráfica.
- S4 "Botón \"+\", barra agrupada, iconos": global "+" asking what to add; sidebar grouped Día a día / Planear / Lo mío; distinct icons; Nueva cuenta in two steps (type, then data); Tarjetas and Deudas linked.
- S5 "Familia completa y MCP al día": rename/delete member; edit/delete family expense; "me lo pagó" reimbursement; what each person owes; MCP tools for all of it and for everything added here; `list_accounts` says the account type.
- S6 "Suscripciones, reportes, calendario": all subscriptions with monthly and yearly cost and price rises; reports month vs month, by payee, net worth, CSV export; calendar of cuts, payments and charges.
- S7 "todo con su nmcp correspondiente": every feature above ships with its MCP tool in the same task.

## Tasks
- T0 | S0 | inline | done (f7ce202, 6634946)
- T1 | S1, S7 | inline | done, MCP save_transfer (RED then GREEN core + mcp)
- T2 | S2, S7 | inline | done, MCP update_account + delete_account (core + mcp tests)
- T3 | S3, S7 | inline | done, MCP save_loan + save_investment_value + get_assets
- T4 | S4, S7 | inline | done (UI only, no new data, so no MCP tool)
- T5 | S5, S7 | inline | done, MCP family member, card, charge and reimbursement tools; list_family shows charges and what each owes
- T6 | S6, S7 | inline | done, MCP get_subscriptions, get_report, get_calendar, export_csv

## Log
- L1 (2026-12-14) User request verbatim: "/goal acabar las 6 fases", referring to the phase table of the previous report (phases 0 to 6).
- L2 Scope assumption: other ideas in that report (automations, new MCP analysis tools, tech debt) are not phases and are out of scope.
- L3 Schema changes are batched; the installed 0.10.6 cannot open a migrated database, so shipping needs a new release.
- L4 (2026-12-14) User verbatim: "todo con su nmcp correspondiente" (recorded as S7).
- L5 Independent verifier (baseline aaaf528): v13 to v14 migration clean (rows unchanged, integrity and foreign keys ok); 8 defects in S1, S2, S3, S5, S6. Fixed in one batch with regression tests (201 rust tests, 73 desktop tests, svelte-check 0 errors). Recheck limited to those 8.
- L6 Known minor gaps, not fixed: importing a bank statement can duplicate a transfer side; transfers to off-budget accounts do not reduce "to budget"; a loan's opening entry counts in spending_by_category; delete_account also drops card terms and installments of an unused account.
- L7 Recheck: all 8 fixed; the fix broke deleting a charge paid back without an account. Fixed with a test (202 rust tests pass). Phases 0 to 6 complete; release, push and PR are the user's call.
- L8 Real debug app on a demo database: 17 QA scripts pass (desktop/qa/fases.js covers the six phases); rendimiento.js cannot run with a hidden window (needs animation frames). Restored the Apariencia button the account page had lost. Fixed three gaps: import duplicates of transfer sides, loan opening counted as spending, deleting an account with installments. Remaining by design: a transfer to an off-budget account does not reduce "to budget".
- L9 2026-12-14 Closed both limits: a transfer to or from an off-budget account takes an optional category on the on-budget side (counted in budget and spending only while it crosses the budget; no migration); import flags a transfer side only when the bank wording sounds like a transfer. 205 rust, 74 desktop tests, fases.js 26/26 in the real app.
- L10 Verifier on 2b7ae1f: rules pass; fixed its findings (MCP could not remove a transfer category, report omitted categorized transfers, unknown category gave a raw error, "Mercado Pago"/"PAGO OXXO" counted as transfer wording). 207 rust, 74 desktop tests.
