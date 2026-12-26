Objective: movements say what was bought and where, everything has its own SVG, and an installable skill teaches agents to record it.
Branch: feat/product-and-shop · Delivery: ask-on-risk · Runner: `cargo test -p finanzas-core -p finanzas-mcp -p finanzas-desktop`; `pnpm --dir desktop check && pnpm --dir desktop test`; `desktop/qa/run.sh desktop/qa/producto.js`

## Specs

- S1 "esto que es un producto que compre, no tenemos la opcion d eproducto": optional product on a movement, apart from notes; in the form, list, detail, search, CSV and MCP.
- S2 "la opcion de amazon mercado libre o tienda online me gustaria que tiviera un svg distinto e iconos y seleccionables distintos tambien por el mcp".
- S3 "hazme una revision de que estemos al dia de la app con mcp": close the gaps found (see Log).
- S4 "si es compra en linea o fisica": a physical shop can be chosen too.
- S5 "que todo tenga su svg propio, eso de las letras es un diseño que no me gusta": no initials anywhere.
- S6 "la skill este bien documentada [...] poder tenerl instalada dentro del repo con un boton de facil instalacion, y que sepa bien el agente que poner, como ponerlo".

## Tasks

- T1 [S1 S2 S4] inline: core table `entry_purchase` (schema 16), shop recognised by merchant name. Risk: item 1 (migration).
- T2 [S1 S2 S3 S4] inline: MCP fields and parity gaps.
- T3 [S1 S2 S4 S5] inline: app form, list, detail and icons.
- T4 [S6] inline: `skills/finanzas/SKILL.md` and the install button in Ajustes, Agentes MCP.

## Log

- L1 (2026-12-26) User: quotes in S1-S3. L2 (same day, mid-task) User: quotes in S4-S6, with a screenshot of an Amazon order page.
- L3 MCP gaps found: `update_transaction` could not move a movement to another account nor remove its category; `get_transactions` had no text search; `get_report` lacked daily net worth; `get_budget_month` lacked uncategorized income; `get_upcoming` lacked autoPost; last four digits of family and credit cards could be written but not read. App-only on purpose: file pickers (imports), launch at login, test notification.
- L4 (same day) User: agent permissions "de facil acceso dentro de la app"; "todos los agentes todo por defaiult no solo codex". Done: three switches, all on, enforced by finanzas-mcp on every call; client setups that do not ask each time.
- L5 User asked for a huge SVG catalog, then narrowed it: "como lo estas haciendo esta increible, solo las que no o tenga la app que peda poner imagenes" and "o que pueda poner svg si hay online mejor, como niveles d eprefgerencia". Done: table `logo` by name (schema 16), `set_logo`/`list_logos`, dialog in the app, order of preference in the skill.
- L6 User: "EL color donde van los svg [...] se ven muy ia slop". Done: no tinted squares; generic icons are neutral, color stays in real logos and the category dot.
- L7 Correction to L3: card digits stay out of MCP answers on purpose (existing tests); not a gap.
- L8 T1-T4 done. Evidence: Rust suites, clippy, svelte-check, node tests and QA producto, detalles, paridad pass (suscripciones, movimientos passed before L6).
