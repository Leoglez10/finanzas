Objective: agents (and the user in the app) create native Resumen widgets from data definitions, highly customizable, drawn only with the app's own components.
Branch: feat/widgets · Delivery: ask-on-risk · Runner: `cargo test -p finanzas-core -p finanzas-mcp -p finanzas-desktop`; `pnpm --dir desktop check && pnpm --dir desktop test`; `desktop/qa/run.sh desktop/qa/widgets.js` and `desktop/qa/widgets-propios.js`

## Specs

- S1 "si le pides al agente de que creame un widget de esto y esto pueda hacerlo nativamente con la app"
- S2 "un widget con muchisimas, demasiadas maneras de personalizar todo lo de la app a tu medida"
- S3 "todo con componentes nuestros de la app"
- S4 (assumption) The same widgets can be made, edited, duplicated and deleted in the app, with a live preview.
- S5 (assumption) An agent can also reorder, resize, hide and show the widgets of Resumen.

## Decisions

- A widget is data, never code: no HTML, CSS or scripts from the agent. Unknown fields and values are refused.
- Definitions live in the profile's database (table `widget`, schema 17), so they travel with its backups. The arrangement moves
  from localStorage to `settings['dashboard']` in the same database, so agents can change it; the old one is taken over once.
- A new widget shows on Resumen at once, at the bottom, and the agent notice links to it. Existing agent permissions apply.
- Rust works the numbers out into one shape (`WidgetData`) that every component draws; the agent gets the same numbers back.

## Tasks

- [x] T1 [S1 S2] inline: core definitions, validation, storage and data. Risk: item 1 (migration). c0e23f8
- [x] T2 [S1 S5] inline: MCP tools `get_dashboard`, `save_widget`, `delete_widget`, `arrange_dashboard`; notice and skill. 3e520f0
- [x] T3 [S2 S3 S4] inline: app commands, drawing, editor, layout in the database. Risk: item 1 (layout takeover).

## Log

- L1 (2026-12-26) User: "y en un futuro poder agregar una implementaciom de que si le pides al agente de que creame un widget de esto y esto pueda hacerlo nativamente con la app, un widget con muchisimas, demasiadas maneras de personalizar todo lo de la app a tu medida. todo con componentes nuestros de la app. como segunda etapa del desarrollo". Then: "la segunda etapa hazla de una vez".
- L2 Stage 1 (free grid) committed as f45490e. Another session works on feat/tab-views; the user wants one joint release.
- L3 Checks: `cargo test --workspace` ok; `pnpm check` 0 errors; `pnpm test` 96 pass; QA in the real app without failures: widgets, widgets-propios, reportes, responsive, detalles, rendimiento (drag p95 19 ms). A real MCP process made a widget while the app was open: it appeared, and the notice led to it.
- L4 Independent verification of f45490e..5f9f915: migration and existing MCP tools passed, no blockers, seven defects, all fixed with tests: an agent's arrangement dropped the narrow one; an arrangement from 0.19 was lost if an agent arranged first (`moved` marks what it asked for); goals and rows of count widgets were scaled as money; movements dated ahead had no column; extreme custom dates froze the app (now 1900-2100); a deleted account left its widgets uneditable, or showing the account that got its id. Also: the search text is limited to 200 characters, and an arrangement is never saved to another profile. The fixes were checked by their tests and QA, not by a second independent pass.
- L5 Known and deliberate: spending without a category counts in a widget, as in Reportes, and not in the Gastos figure of Resumen.
