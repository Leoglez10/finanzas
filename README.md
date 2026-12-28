<p align="center"><img src="packaging/icon/finanzas-1024.png" width="128" alt="Finanzas icon"></p>

# Finanzas

[![Latest release](https://img.shields.io/github/v/release/Leoglez10/finanzas?label=versi%C3%B3n)](https://github.com/Leoglez10/finanzas/releases/latest)
[![Rust CI](https://github.com/Leoglez10/finanzas/actions/workflows/rust.yml/badge.svg)](https://github.com/Leoglez10/finanzas/actions/workflows/rust.yml)
[![Release](https://github.com/Leoglez10/finanzas/actions/workflows/release.yml/badge.svg)](https://github.com/Leoglez10/finanzas/actions/workflows/release.yml)
[![Downloads](https://img.shields.io/github/downloads/Leoglez10/finanzas/total)](https://github.com/Leoglez10/finanzas/releases)
[![Website](https://img.shields.io/badge/web-leoglez10.github.io%2Ffinanzas-155E75)](https://leoglez10.github.io/finanzas/)

Local personal finance app for macOS, Windows and Linux, built with [Tauri](https://tauri.app) (Rust core, Svelte interface).
See at a glance how much money is left this month, plan envelope budgets, never miss a scheduled
payment, and let AI assistants read and record your finances through MCP.
The interface is in Spanish. Website: **[leoglez10.github.io/finanzas](https://leoglez10.github.io/finanzas/)**.

<p align="center"><img src="site/img/demo-light.webp" width="900" alt="Resumen screen: projected balance, payments due, spending by category, income vs expenses and monthly budget"></p>

Everything stays on your computer: no account, cloud or telemetry.

## Contents

- [Quick start](#quick-start)
- [Features](#features)
- [Using the app](#using-the-app)
- [Install](#install)
- [Data location and backups](#data-location-and-backups)
- [Goals and wishes](#goals-and-wishes)
- [MCP server](#mcp-server)
- [Import](#import)
- [Troubleshooting](#troubleshooting)
- [Limitations](#limitations)
- [Development](#development)
- [Releasing](#releasing)
- [Feedback Worker](#feedback-worker)
- [Legacy Swift app](#legacy-swift-app)

## Quick start

1. Download the installer for your system from the [Install](#install) table (always the latest release).
2. Open **Finanzas** and follow **Primeros pasos** on the Resumen: create an account, record your income, assign it in Presupuesto.
3. Add recurring bills in **Próximos pagos** so the projected balance knows what is still due.

## Features

- **Resumen** — any month or range of months at a glance (this month, last month, 3 or 6 months, this or last year,
  or a hand-picked range): how much is left after scheduled payments and money set aside in cajitas (Gastado / Por pagar / Apartado / Libre), payments due,
  income and expenses against the same span before, spending by category and income vs expenses.
  **Personalizar** lets you drag widgets anywhere, resize them by column and hide them; the layout is saved per profile.
  **Crear widget** makes your own, with a live preview: pick the data, filters, grouping, one of thirteen ways to draw it, a goal,
  colors and size. Or ask your AI agent for it in your own words.
  Widgets include budget, recent movements, balance per account and goals. Every chart column and category opens its movements.
  A **Primeros pasos** checklist guides a new database.
- **Movimientos** — all accounts or one, grouped by day, with search, type, category and period filters
  (this week, this month, last month, 3 months, this year or a day range picked on a calendar); inflow and outflow
  follow the period. Double-click, or press Enter on the focused cell, to change an amount or a category in place. The category
  list has a + on each group to add a new one on the spot.
- **Presupuesto** — monthly envelope budget: type an amount, `+100` / `-50` to add or subtract, or math such as `550*2`;
  copy last month's amounts; each category shows its progress and whether it is on track, close or over.
  The top says what is really free after categories, debts and payments due, and **Sugerencias** proposes the month with the
  reason for each amount, counting only your part: change or leave out any of them and apply the rest at once.
- **Próximos pagos** — overdue, this week and later payments with projected balances; register or skip each one,
  and schedule one-off or recurring payments that can register themselves. For the rest, the app asks "did you pay it?"
  when you open it and once a day as a system notification, until you say yes; without an account yet, it asks where
  the money came from (an account of yours or a family member).
- **Deseos y metas** — purchases, trips, experiences and savings funds with a target date, the monthly amount to
  set aside, line items, history, achievements and movement tags (see [Goals](#goals-and-wishes)).
- **Apartados** — cajitas inside a card or account for money you do not mean to touch: it stays yours but is not
  counted as money to spend.
- **Deudas** (turn it on in **Ajustes → Deudas**) — credit cards and loans in one place. Card details (limit,
  cut and due days, annual rate, minimum payment) are all optional; the more you add, the more it tells you: what
  to pay before the due date to avoid interest, the minimum, the interest if you only pay that, and which debt to
  pay first. Purchases in monthly installments (MSI or with interest) show what is billed each cut and what is left.
  Also available as a Resumen widget.
- **Tarjetas** — every account as what it is (credit, debit, cash, savings, loan, investment), with optional last four
  digits, the charges and subscriptions of each card, your own and your family's. The account type is picked when you
  create it; an existing account can be converted. Only the last four digits are ever stored.
- **Transferencias** — move money between your own accounts (pay a card, save, withdraw cash). It is neither income nor
  spending, except that a transfer to or from an account kept off the budget takes a category and counts against it.
- **Cuentas, préstamos e inversiones** — rename, retype, close or delete an account. A loan keeps its amount, rate and
  monthly payment and shows what is owed, the end date and the interest left (and what paying extra changes); an
  investment keeps what it is worth on each day and shows the gain over what you put in.
- **Familia** — what you pay for family members with your own account or their card, what they have paid back, and
  their subscriptions (record the next charge or stop one). When they pay with their card or cash, split the expense
  between you and other members: your part shows as covered by them in Suscripciones and Reportes, never as your spending.
- **Suscripciones, Calendario y Reportes** — every recurring payment by month and year, card cuts, due days and loan
  payments and what family members pay in a calendar, and twelve months of income, spending and net worth with the month against the one before.
- **Undo instead of "are you sure?"** — deleting, registering, importing or editing shows **Deshacer** (or press ⌘Z).
  Only deleting a whole profile asks first, because it removes its database.
- **Command palette (⌘K)** — commands, payees, `uber 120 ayer` to record a movement, `apartar 200 playstation`, themes and profiles, and
  `editar gym` (or just `gym`) to open a scheduled payment, goal or movement for editing.
- **Edit from where you see it** — click a payment, movement, goal or installment name to edit it; right-click a row
  for its actions (edit, duplicate, filter by category, open the account, register, skip, archive, delete). Summary
  cards and account or category names take you to what they show.
- **Quick capture (⌥⇧F)** — a small window from any app: type `super 450.50 tarjeta`, press Enter. Payee spelling,
  category and account come from your own history.
- **CSV, Excel and PDF import** — drop a bank CSV, .xlsx, .xls, .ods or PDF statement on the window (or ⌘I). PDF
  text is laid out under its header columns, so charges and deposits stay apart; dates without a year ("03/NOV")
  take the statement's year. Password-protected or scanned PDFs are refused with a message. Columns are found by
  header name and by content, title and total rows are skipped, and date order, decimal comma, cargo/abono columns
  and card statements with positive purchases are read from the data. Workbooks with several sheets (one per month)
  are combined, bank descriptions are cleaned ("COMPRA OXXO CENTRO 1234 GDL MX" → "Oxxo Centro Gdl", original kept
  in the note) and descriptions that wrap onto a second row are joined. Anything unsure is asked once in the preview
  and remembered for that bank, together with its account. The preview marks duplicates, rows repeated inside the
  file and broken rows; all rows or none are imported.
- **Menu-bar icon and reminders** — balance and next payment in the menu bar; system notifications before each payment
  arrive while Finanzas runs (closing the window keeps it in the menu bar).
- **Ajustes** — profiles (separate data, for example personal and business), six color themes with light/dark mode,
  reminders, import, database location, MCP agents and updates.
- A local **MCP server** for AI assistants (see [MCP server](#mcp-server)).

<p align="center">
  <img src="site/img/resumen-panel.webp" width="440" alt="Resumen in edit mode: widgets with move, resize and hide buttons">
  <img src="site/img/metas-panel.webp" width="440" alt="A trip goal with line items, history and the monthly amount to set aside">
</p>
<p align="center">
  <img src="site/img/presupuesto-light.webp" width="440" alt="Presupuesto screen">
  <img src="site/img/proximos-dark.webp" width="440" alt="Próximos pagos screen in dark mode">
</p>

## Using the app

Keyboard shortcuts (⌘ on macOS, Ctrl on Windows and Linux); they are also listed in **Ajustes › Atajos**:

| Shortcut | Action |
|---|---|
| ⌘K | Command palette |
| ⌥⇧F | Quick capture, from any app |
| ⌘N / ⇧⌘N | New expense / new income |
| ⌘1 … ⌘5 | Resumen, Movimientos, Presupuesto, Próximos pagos, Deseos |
| ⌘, | Ajustes |
| ⌘F | Search movements |
| ⌘I | Import a CSV or Excel file |
| ⌘S | Collapse or expand the sidebar (it also collapses to icons in narrow windows) |
| ⌘Z | Undo the last change |
| Enter | Confirm a dialog; on a focused amount or category cell in Movimientos, edit it |
| ⇧⌘L | Switch light / dark |
| Esc | Close a dialog or cancel an edit |

## Install

These links always download the latest release ([all releases](https://github.com/Leoglez10/finanzas/releases)):

| Platform | Download | Notes |
|---|---|---|
| macOS 11+ (Apple Silicon) | [Finanzas-macos-arm64.dmg](https://github.com/Leoglez10/finanzas/releases/latest/download/Finanzas-macos-arm64.dmg) | Drag Finanzas to Applications; the first time, right-click the app and choose Open. |
| Windows 10/11 (x64) | [Finanzas-windows-x64-setup.exe](https://github.com/Leoglez10/finanzas/releases/latest/download/Finanzas-windows-x64-setup.exe) | If SmartScreen appears, choose More info → Run anyway. |
| Linux (Debian/Ubuntu, x86_64) | [finanzas-linux-amd64.deb](https://github.com/Leoglez10/finanzas/releases/latest/download/finanzas-linux-amd64.deb) | `sudo apt install ./finanzas-linux-amd64.deb` |
| Linux (other, x86_64) | [Finanzas-linux-x86_64.AppImage](https://github.com/Leoglez10/finanzas/releases/latest/download/Finanzas-linux-x86_64.AppImage) | `chmod +x` and run; updates itself. A plain [tar.gz](https://github.com/Leoglez10/finanzas/releases/latest/download/finanzas-linux-x86_64.tar.gz) of the binaries is also published. |

**macOS with Homebrew** (this repository is its own tap; also links `finanzas-mcp` into your `PATH`):

```sh
brew tap leoglez10/finanzas https://github.com/Leoglez10/finanzas
brew trust leoglez10/finanzas   # recent Homebrew asks to trust third-party taps
brew install --cask finanzas
```

**Updates:** Finanzas checks GitHub Releases when it opens (turn it off in *Ajustes › Actualizaciones*). When there is
a new version, the sidebar offers **Instalar actualización**; it downloads, verifies the signature and asks to restart.
Homebrew installs the app but leaves updates to it (`auto_updates true`); `brew upgrade --greedy` still works.
The `.deb` and the tar.gz do not update themselves; reinstall them from this table.

The installers are not signed by Apple or Microsoft. Each one also ships the MCP server (`finanzas-mcp`).
Your data lives outside the app (see below), so reinstalling or upgrading keeps it.

**Uninstall:** macOS, drag `Finanzas.app` to the Trash; Windows, *Settings › Apps*; Debian/Ubuntu,
`sudo apt remove finanzas`. None of these delete your database.

### Requirements to build from source

- Rust stable, Node.js 24 and pnpm 11.
- Platform dependencies:

| Platform | Dependencies |
|---|---|
| macOS | Xcode Command Line Tools (`xcode-select --install`) |
| Windows | Microsoft C++ Build Tools (Desktop development with C++) and WebView2 (included in Windows 11) |
| Debian/Ubuntu | `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev` |

### From source

```sh
bash scripts/dev.sh      # hot reload; FINANZAS_DB=<path> uses another database
bash scripts/build.sh    # release bundles in target/release/bundle/
```

## Data location and backups

The app and MCP server share one SQLite database (WAL mode). Set `FINANZAS_DB` to use a different file;
otherwise the default is the platform data directory. That file is the **Personal** profile. Other profiles
(create, switch, rename, hide or delete them in **Ajustes › Perfil**) are `<name>.db` files in the
same folder, and settings are shared. Deleting a profile removes its file permanently; Personal cannot be deleted.

| Platform | Default database |
|---|---|
| macOS | `~/Library/Application Support/Finanzas/finanzas.db` |
| Windows | `%APPDATA%\Finanzas\finanzas.db` |
| Linux | `~/.local/share/Finanzas/finanzas.db` (or `$XDG_DATA_HOME/Finanzas/finanzas.db`) |

**Backup:** close the app and any MCP client using it, then copy `finanzas.db` (and `finanzas.db-wal` /
`finanzas.db-shm` if present). **Restore:** with the app closed, put the copies back in the same folder.
**Ajustes › Datos** shows which database the app is using.

## Goals and wishes

Open **Deseos y metas** and choose **Nueva meta**: a purchase, a trip, an experience or a savings fund.

- **Target date** — the card says how much to set aside each month to get there on time, or that it is overdue.
- **Line items** — split a trip into flight, hotel, food…; the price is their sum and each item can be marked as paid.
- **Set money aside** from available category funds without recording an expense; every change is kept in a dated
  history with a chart. Reservations never move account balances and cannot claim the same category funds twice.
- **Cumplida** records the expense (one movement per unpaid item) and keeps the goal as an achievement.
- **Tag movements** with a goal and item from the movement dialog to compare spent with planned.

See [the rules](docs/wishes.md): evaluation, the 30-day horizon, the monthly amount and the database migrations
(schema version 7). Back up before upgrading; an older app refuses a newer database without changing it.

## MCP server

`finanzas-mcp` is a stdio MCP server over the same database. It works while the app is closed.
Point your MCP client at the installed binary:

| Platform | Command path |
|---|---|
| macOS | `/Applications/Finanzas.app/Contents/MacOS/finanzas-mcp` |
| Windows | `%LOCALAPPDATA%\Programs\Finanzas\finanzas-mcp.exe` |
| Linux (.deb) | `/usr/bin/finanzas-mcp` |
| From source | `target/release/finanzas-mcp` after `cargo build --release -p finanzas-mcp` |

```json
{
  "mcpServers": {
    "finanzas": { "command": "/Applications/Finanzas.app/Contents/MacOS/finanzas-mcp" }
  }
}
```

Optionally set `FINANZAS_DB` in the client's environment to use the same non-default database as the app.
Amounts are decimal currency units (negative for outflows); dates use `YYYY-MM-DD` and months use `YYYY-MM`.
**Ajustes → Agentes IA** shows Claude, Codex and OpenCode with a green dot while that client has the server running
(the server refreshes `mcp-clients/<agent>` beside the database every 30 s), and copies each client's setup.

The same page has:

- **Permissions** for every agent, all on by default: record and edit, delete, and change settings and profiles. `finanzas-mcp` checks them on every call; reading is always allowed.
- **A skill** ([`skills/finanzas`](skills/finanzas/SKILL.md)) that teaches an agent to record a purchase from a sentence or a screenshot. One button copies it to Claude (`~/.claude/skills`), Codex (`~/.agents/skills`) and OpenCode (`~/.config/opencode/skills`).

Every tool accepts an optional `perfil` (default `personal`, or the name of a profile created in the app, such as `negocio`) to choose which profile's data it uses.

| Tool | Purpose |
|---|---|
| `list_wishes` | List active goals with evaluation, monthly plan, line items, history and tagged spending (`includeArchived` optional) |
| `save_wish` | Create or replace details (`id` optional, `name` and `price` required; `kind`, `targetDate`, `items` optional) |
| `reserve_wish` | Set an absolute reservation (`id`, `amount`; zero releases funds) |
| `archive_wish` | Archive a wish and release funds (`id`) |
| `evaluate_wish` | Explain budget fit and 30-day cash shortfalls (`id`) |
| `list_accounts` | List accounts and balances |
| `get_transactions` | Query transactions by date, account, category or text; each one carries its product and shop |
| `list_categories` | List category groups and categories |
| `get_budget_month` | Get a monthly envelope budget: real money, what is left to assign and each category, with what was bought by card |
| `suggest_budget` | Propose the current month from debts, payments due, who pays them and usual spending; says what is really free. Changes nothing |
| `spending_by_category` | Summarize outflows by category |
| `add_transaction` | Add a transaction; a purchase takes `product` and `shop` (`amazon`, `mercadolibre`, `online`, `physical`) |
| `update_transaction` | Update a transaction, including its account, category (null clears it), product and shop |
| `delete_transaction` | Delete a transaction |
| `set_budget_amount` | Assign a monthly category amount |
| `list_schedules` | List scheduled payments |
| `skip_schedule` | Skip a scheduled payment |
| `get_upcoming` | Get upcoming payments and projected balances |
| `get_debts` | Credit cards and loans: what you owe, what to pay to avoid interest, minimum and installments |
| `set_card_terms` | Mark an account as a credit card and set its limit, cut and due days, rate and minimum |
| `set_payer` | Say that a relative pays part or all of a payment, goal or debt, so plans count only your share |
| `save_installment` | Add or change a purchase paid in monthly installments (MSI or with interest) |
| `delete_installment` | Delete an installment plan |
| `create_account` | Create an account with an optional opening balance, icon, color and image |
| `set_account_style` | Change an account's icon, color or image (e.g. a bank logo saved locally) |
| `create_category` / `update_category` / `save_category_group` | Create, rename or hide categories and groups |
| `save_schedule` / `post_schedule` / `delete_schedule` | Create or edit scheduled payments (recurring or once, with or without an account yet), record the next one as it was really paid, delete |
| `list_family` | List family members with their cards, subscriptions, charges and what each one owes you |
| `save_family_subscription` / `delete_family_subscription` | Create, edit, split or delete a family member's subscription |
| `set_wish_item_paid` / `complete_wish` / `tag_transaction` | Mark goal items paid, complete a goal, tag movements with a goal |
| `get_overview` | The Resumen numbers for a month or a range |
| `add_transactions` | Add many transactions at once, all or none |
| `list_profiles` | List profiles to use with `perfil` |
| `save_transfer` | Move money between own accounts (neither income nor spending) |
| `update_account` / `delete_account` | Rename, retype, close or reopen an account; delete an unused one |
| `save_loan` / `save_investment_value` / `get_assets` | Loan data, investment market value, and both summarized |
| `save_family_member` / `delete_family_member` | Add, rename or delete a family member |
| `save_family_card` / `delete_family_card` | A family member's own cards or cash |
| `save_family_charge` / `delete_family_charge` / `set_family_reimbursed` | Family expenses, how they are split and their paybacks |
| `post_family_subscription` / `stop_family_subscription` | Record a family subscription's charge now, or stop it |
| `restore_wish` / `restore_schedule` | Take a wish out of the archive; put a schedule back after a skip |
| `get_debit_cards` / `set_debit_card` | Accounts marked as debit cards (last four digits or hidden) |
| `get_settings` / `update_settings` | App preferences: reminders, theme, tray, hidden profiles |
| `create_profile` / `switch_profile` / `rename_profile` / `delete_profile` | Manage profiles; rename and delete refuse the profile the app opens, delete needs `confirm` |
| `get_subscriptions` | Recurring payments with monthly and yearly cost and price changes |
| `get_report` | Twelve months of income, spending and net worth; month against month by category and payee; net worth by day |
| `get_calendar` | Card cuts and due days, loan payments, scheduled movements and what family members pay in a month |
| `list_logos` / `set_logo` | Image of a merchant or subscription, from an https link or a local file (SVG preferred) |
| `export_csv` | All movements as CSV |
| `get_dashboard` / `save_widget` / `delete_widget` / `arrange_dashboard` | Resumen: make widgets from a definition (source, filters, grouping, component, goal, look), delete them, and reorder, resize or hide any |

## Import

**Bank CSV or Excel:** drop the file on the window, press ⌘I, or use *Movimientos › Importar* or *Ajustes › Datos*.
*Columnas del archivo* shows what each column was read as; change any of them, the date order, the decimal mark or
"Los gastos vienen en positivo", and the choice (with the account and the sheets left out) is remembered for files
with the same headers. *Hojas del archivo* lists a workbook's sheets; sheets without movements are greyed out. Pick the account; the preview marks duplicates (same day, payee and amount in that account) and rows that
cannot be read. Nothing is written until you confirm, and **Deshacer** removes the whole import.

**Another finance app:** *Ajustes › Datos* copies data into an empty profile. **Desde Actual Budget** accepts
`db.sqlite` or a backup `.zip`; **Desde la app anterior de Mac** reads the old SwiftData store
(`~/Library/Application Support/Finanzas/Finanzas.store`) read-only.

## Troubleshooting

| Problem | What to do |
|---|---|
| macOS says the app "cannot be opened" or is from an unidentified developer | Right-click `Finanzas.app` › Open once (the app is not notarized). |
| Windows SmartScreen blocks the installer | More info › Run anyway. |
| Linux: the window does not open | Install WebKitGTK 4.1 (`libwebkit2gtk-4.1-0`), or use the AppImage. |
| "No se pudo abrir la base de datos" | Check that the folder in [Data location](#data-location-and-backups) is writable, or that `FINANZAS_DB` points to a valid path. |
| Import refuses to run | Import only works into an empty database; use a new `FINANZAS_DB` file or start fresh. |
| MCP client sees different data than the app | Both must use the same database: set the same `FINANZAS_DB` in both, or neither. |

## Limitations

- Installers are not signed by Apple or Microsoft; macOS builds are Apple Silicon only and Linux builds are x86_64 only.
- Reminders and automatic payments run while Finanzas is open (the menu-bar icon keeps it running with the window closed).
- Single user, single device: there is no sync between computers.
- The interface is Spanish only; amounts are shown as `$1,234.56`.

## Development

```sh
FINANZAS_DB=$(mktemp -d)/test.db cargo nextest run --workspace --exclude finanzas-desktop  # brew install cargo-nextest; `cargo test` works too
cargo clippy --workspace --all-targets -- -D warnings
pnpm --dir desktop check && pnpm --dir desktop test     # types and the CSV / quick-capture parsers
```

Always run tests with `FINANZAS_DB` pointing at a scratch file. To look at the app with demo data:

```sh
(cd desktop/src-tauri && cargo run --example demo_db -- /tmp/finanzas-demo/finanzas.db)
FINANZAS_DB=/tmp/finanzas-demo/finanzas.db bash scripts/dev.sh
```

`desktop/qa/` holds scripts that drive the real app on a throwaway demo database (debug builds only). They never touch
your data. Start `pnpm --dir desktop dev`, then:

```sh
blood run desktop/qa/qa.blood                      # every script, 6 apps at once (about a minute); needs Blood
blood run desktop/qa/qa.blood -- deseos cuentas    # only these
desktop/qa/run.sh desktop/qa/movimientos.js        # one script with all its PASS/FAIL lines; needs only bash
```

A `wait(ms)` in a script is a ceiling: it ends as soon as the app is idle (`desktop/qa/fixtures/settle.js`).

To drive the running app by hand or from an agent, build it with [tauri-pilot](https://github.com/mpiton/tauri-pilot)
(`cargo install tauri-pilot-cli`). The `pilot` feature is off by default and never ships:

```sh
(cd desktop/src-tauri && FINANZAS_DB=/tmp/finanzas-demo/finanzas.db cargo run --features pilot)
tauri-pilot snapshot -i     # what is on screen, with a ref for each control
tauri-pilot click @e8
```

| Path | Contents |
|---|---|
| `crates/finanzas-core` | Domain, SQLite store, services and importers |
| `crates/finanzas-mcp` | MCP stdio server |
| `desktop/src-tauri` | Tauri app: commands over finanzas-core, menu, menu-bar icon, reminders, updater |
| `desktop/src` | Svelte interface (`screens/`, `components/`, `lib/` state, parsers and formatting) |
| `desktop/qa` | Scripts that drive the real app |
| `design/redesign` | The approved interface prototype |
| `packaging/icon` | App icon source (`finanzas.svg`, `finanzas-1024.png`) |
| `scripts/` | `dev.sh`, `build.sh` |
| `site/` | Project website (GitHub Pages), built with the [taste-skill](https://github.com/Leonxlnx/taste-skill) kit (MIT, files in `site/assets/`) |
| `.github/workflows/` | `rust.yml` tests on every PR and on `main`; `release.yml` installers, update feed and releases; `pages.yml` website |

## Releasing

Releases are automatic: bump `version` in the root `Cargo.toml` and merge to `main`.
`release.yml` sees that `v<version>` has no release yet, builds the installers on macOS, Windows and Linux,
creates the tag, publishes the GitHub Release with a signed `latest.json` for the in-app updater, and points the
Homebrew cask at the new `.dmg`. Pushing a `v*` tag by hand also works; pull requests that touch the desktop
bundle build the installers as artifacts without publishing.

Update signatures need the repository secrets `TAURI_SIGNING_PRIVATE_KEY` (the key file's contents) and
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (empty if the key has none). The public key is in
`desktop/src-tauri/tauri.conf.json`; losing the private key means existing installs can no longer update.
`bash scripts/build.sh` makes the same bundles locally. The website in `site/` is published by `pages.yml`
whenever `site/` changes on `main`.

The macOS 26+ icon ships precompiled as `desktop/src-tauri/icons/Assets.car`, because the Xcode 26.6 on the CI runner
crashes on it. After editing `icons/Icon.icon`, rebuild it with Xcode 27 or later, from `desktop/src-tauri/icons`:

```bash
xcrun actool "$PWD/Icon.icon" --compile "$TMPDIR" --app-icon Icon --include-all-app-icons --platform macosx \
  --target-device mac --minimum-deployment-target 26.0 --output-partial-info-plist "$TMPDIR/icon.plist"
cp "$TMPDIR/Assets.car" .
```

## Feedback Worker

**Ajustes → Fallas y mejoras** sends a bug report or idea to `worker/feedback`, a Cloudflare Worker that opens a GitHub issue labeled `bug` or `enhancement` plus `desde-la-app`. It sends only the typed text, the app version and the OS, and allows 5 reports per minute per IP. Security issues go through [SECURITY.md](SECURITY.md), never this form.

```bash
cd worker/feedback
npm test                                  # validation rules
npx wrangler@4 secret put GITHUB_TOKEN    # fine-grained token: Issues read/write on this repo only
npx wrangler@4 secret put RESEND_API_KEY  # optional: email on every report, via Resend
npx wrangler@4 secret put NOTIFY_EMAIL    # the Resend account address that receives it
npx wrangler@4 deploy
```

When the token expires, reports fail with "No se pudo crear el reporte" until you upload a new one.

## Legacy Swift app

The SwiftUI app under `Finanzas/`, `FinanzasKit/` and `FinanzasMCP/` still builds with the old
macOS instructions until it is removed. It requires macOS 15+, Xcode 16+ and XcodeGen:

```sh
xcodegen
xcodebuild -project Finanzas.xcodeproj -scheme Finanzas -configuration Release -derivedDataPath build build
cp -R build/Build/Products/Release/Finanzas.app /Applications/
swift test --package-path FinanzasKit
```

Its store is `~/Library/Application Support/Finanzas/Finanzas.store`; `FINANZAS_STORE` overrides it.
The ad-hoc signed app may require right-click › Open on first launch.

## Built with
[![Built with Gentle-AI](https://raw.githubusercontent.com/Gentleman-Programming/gentle-ai/main/docs/assets/brand/built-with-gentle-ai.png)](https://github.com/Gentleman-Programming/gentle-ai)

## License

[MIT](LICENSE)
