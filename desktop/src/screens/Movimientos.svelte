<script lang="ts">
  import AssetPanel from "../components/AssetPanel.svelte";
  import { accountType } from "../lib/accounts";
  import { tick, untrack } from "svelte";
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { openEntry } from "../lib/dialogs.svelte";
  import { showMenu, type MenuEntry } from "../lib/contextmenu";
  import { runCommand } from "../lib/commands.svelte";
  import { categoryColor, money, parseDay } from "../lib/format";
  import { entryMark, entryKind, opens, showEntry } from "../lib/details";
  import { rangeOfParams, inRange, type Range } from "../lib/period";
  import { norm, parseCents } from "../lib/quick-parse";
  import { remember, toast } from "../lib/undo.svelte";
  import { off, viewIs } from "../lib/views.svelte";
  import Icon from "../components/Icon.svelte";
  import Merchant from "../components/Merchant.svelte";
  import CategoryPicker from "../components/CategoryPicker.svelte";
  import Kpi from "../components/Kpi.svelte";
  import PeriodPicker from "../components/PeriodPicker.svelte";
  import Topbar from "../components/Topbar.svelte";
  import AccountBadge from "../components/AccountBadge.svelte";
  import { openAccountStyle, openAccountEdit, openCard } from "../lib/dialogs.svelte";

  let { accountId = 0 }: { accountId?: number } = $props();
  // Filters live in the route: movimientos?desde=2026-11-01&hasta=2026-11-30&categoria=4 (mes=202611 still works).
  let params = $derived(new URLSearchParams(app.route.split("?")[1] ?? ""));
  let search = $state(new URLSearchParams(location.hash.split("?")[1] ?? "").get("q") ?? "");
  // movimientos?tipo=gastos opens with that filter (the Resumen cards link here).
  let kind = $state<"todos" | "gastos" | "ingresos">((["gastos", "ingresos"] as const).find(k => k === new URLSearchParams(location.hash.split("?")[1] ?? "").get("tipo")) ?? "todos");
  let range = $derived(rangeOfParams(params));
  let categoryFilter = $derived(Number(params.get("categoria")) || 0);
  let rows = $state<api.EntryRow[]>([]);
  let groups = $state<api.CategoryGroup[]>([]);
  let goalNames = $state(new Map<number, string>());
  let editing = $state<{ id: number; field: "amount" } | null>(null);
  let error = $state("");

  $effect(() => {
    void app.version; const id = accountId;
    // ponytail: loads the whole ledger and filters here; page it in SQL when ledgers pass ~20k rows.
    Promise.all([api.entries({ accountId: id || undefined }), api.categoriesGrouped(), api.wishes(true)])
      .then(([r, g, w]) => { rows = r.rows; groups = g; goalNames = new Map(w.map(v => [v.wish.id, v.wish.name])); error = ""; }).catch(e => error = String(e));
  });

  // movimientos?ver=12 shows that movement (the notice of what an agent did links here), once.
  $effect(() => {
    const id = Number(params.get("ver")), row = id && rows.find(r => r.id === id);
    if (row) untrack(() => { showEntry(row, app.today, row.wishId ? goalNames.get(row.wishId) : undefined); go("movimientos"); });
  });
  let account = $derived(app.accounts.find(a => a.id === accountId));
  let pockets = $derived(account ? app.accounts.filter(a => a.pocketOf === account!.id && !a.closed) : []);
  let card = $derived(app.cards.find(c => c.accountId === accountId));
  let categories = $derived(groups.flatMap(g => g.categories));
  let categoryName = $derived(categories.find(c => c.id === categoryFilter)?.name);
  let visible = $derived.by(() => {
    const q = norm(search.trim());
    return rows.filter(r =>
      (kind === "todos" || (kind === "gastos") === (r.amount < 0)) &&
      inRange(r.date, range) &&
      (!categoryFilter || r.categoryId === categoryFilter) &&
      (!q || norm([r.payeeName, r.product, r.categoryName, r.notes, r.accountName].join(" ")).includes(q)));
  });
  let byCategory = $derived(viewIs("categorias"));
  const categoryOf = (r: api.EntryRow) => r.categoryName ?? (r.transferAccountId ? "Transferencias" : "Sin categoría");
  // One block of rows per day, or per category with the largest totals first.
  let blocks = $derived(byCategory
    ? [...Map.groupBy(visible, categoryOf)].sort((a, b) => Math.abs(dayTotal(b[1])) - Math.abs(dayTotal(a[1])))
    : [...Map.groupBy(visible, r => r.date)]);
  // Across all accounts a transfer is money that neither came in nor left.
  let moved = $derived(accountId ? visible : visible.filter(r => !r.transferAccountId));
  const label = (r: api.EntryRow) => r.transferAccount ? `${r.amount < 0 ? "A" : "De"} ${r.transferAccount}` : r.payeeName ?? "Sin comercio";
  let accountKindOf = $derived(account ? accountType(account, app.cards.some(c => c.accountId === account!.id), app.debit[account.id]) : null);
  let inflow = $derived(moved.filter(r => r.amount > 0).reduce((s, r) => s + r.amount, 0));
  let outflow = $derived(-moved.filter(r => r.amount < 0).reduce((s, r) => s + r.amount, 0));
  let balance = $derived(account ? account.balance : app.accounts.filter(a => !a.closed).reduce((s, a) => s + a.balance, 0));
  const dayTotal = (list: api.EntryRow[]) => list.reduce((s, r) => s + r.amount, 0);
  const longDay = (iso: string) => parseDay(iso).toLocaleDateString("es-MX", { weekday: "long", day: "numeric", month: "long", year: parseDay(iso).getFullYear() === app.today.getFullYear() ? undefined : "numeric" });
  const navigate = (p: URLSearchParams) => { const rest = p.toString(); go((accountId ? `cuenta-${accountId}` : "movimientos") + (rest ? `?${rest}` : "")); };
  const clearFilter = (key: string) => { const p = new URLSearchParams(params); p.delete(key); navigate(p); };
  function setRange(r: Range) {
    const p = new URLSearchParams(params); p.delete("mes");
    for (const [key, value] of [["desde", r.from], ["hasta", r.to]]) { if (value) p.set(key, value); else p.delete(key); }
    navigate(p);
  }

  async function change(row: api.EntryRow, patch: Partial<api.EntryInput>) {
    const before = api.inputOf(row);
    try {
      await api.updateEntry(row.id, { ...before, ...patch });
      remember("Movimiento actualizado", () => api.updateEntry(row.id, before).then(refresh));
      await refresh();
    } catch (e) { toast(String(e)); }
  }
  const rowMenu = (r: api.EntryRow): MenuEntry[] => [
    ["Editar…", () => openEntry(entryKind(r), r)],
    ["Duplicar con fecha de hoy…", () => r.transferAccountId
      ? openEntry("transferencia", null, { cents: Math.abs(r.amount), accountId: r.amount < 0 ? r.accountId : r.transferAccountId, toId: r.amount < 0 ? r.transferAccountId : r.accountId!, categoryId: r.transferCategoryId })
      : openEntry(entryKind(r), null, { cents: Math.abs(r.amount), payee: r.payeeName ?? "", categoryId: r.categoryId, accountId: r.accountId, product: r.product, shop: r.shop })],
    r.categoryId !== null && [`Ver solo ${r.categoryName ?? "esta categoría"}`, () => go(`movimientos?categoria=${r.categoryId}`)],
    r.accountId !== null && !accountId && [`Abrir ${r.accountName ?? "la cuenta"}`, () => go(`cuenta-${r.accountId}`)],
    null,
    ["Eliminar", () => remove(r)],
  ];
  async function remove(row: api.EntryRow) {
    const before = api.inputOf(row);
    try {
      await api.deleteEntry(row.id);
      // ponytail: undo re-adds the movement with a new id; a link to its scheduled payment is not restored.
      // A transfer comes back whole, both sides.
      const restore = row.transferAccountId
        ? () => api.saveTransfer(null, { from: row.amount < 0 ? row.accountId! : row.transferAccountId!, to: row.amount < 0 ? row.transferAccountId! : row.accountId!, amount: Math.abs(row.amount), date: row.date, notes: row.notes, categoryId: row.transferCategoryId })
        : () => api.addEntry(before);
      remember(`Eliminado: ${row.transferAccountId ? "transferencia" : row.payeeName ?? "movimiento"}`, () => restore().then(refresh));
      await refresh();
    } catch (e) { toast(String(e)); }
  }
  function commitAmount(row: api.EntryRow, text: string, refocus = false) {
    stopEdit(row.id, "amount", refocus);
    const cents = parseCents(text);
    if (!cents) return toast("Monto no válido: usa 1,250.50");
    if (cents !== row.amount) void change(row, { amount: cents });
  }
  const isEditing = (id: number, field: "amount") => editing?.id === id && editing?.field === field;
  /// Leaves edit mode; from the keyboard the focus goes back to the cell so Tab keeps its place.
  function stopEdit(id: number, field: "amount", refocus: boolean) {
    editing = null;
    if (refocus) void tick().then(() => document.getElementById(`cell-${id}-${field}`)?.focus());
  }
  /// Enter on the cell itself (not on the field inside it) starts the edit, like a double click.
  function cellKey(e: KeyboardEvent, open: () => void) {
    if (e.key === "Enter" && e.target === e.currentTarget) { e.preventDefault(); open(); }
  }
  /// The category cell opens the app's own list of categories under it.
  let picker: CategoryPicker;
  const pickCategory = (row: api.EntryRow, cell: HTMLElement) => picker.open(cell, row.categoryId, categoryId => change(row, { categoryId }));
  function startEdit(id: number, field: "amount") { editing = { id, field }; }
  function focusOnMount(node: HTMLInputElement) { untrack(() => { node.focus(); if (node instanceof HTMLInputElement) node.select(); }); }
</script>

<Topbar title={account?.name ?? "Movimientos"} sub={account ? "Cuenta" : "Todas las cuentas"}>
  {#snippet lead()}{#if account}<button class="badge-btn" title="Cambiar apariencia" aria-label="Cambiar apariencia de {account.name}" onclick={() => openAccountStyle(account!.id)}><AccountBadge {account} size={40} /></button>{/if}{/snippet}
  {#snippet actions()}
    {#if account}<button class="btn ghost" onclick={() => openAccountStyle(account!.id)}><Icon name="star" />Apariencia</button><button class="btn ghost" onclick={() => openAccountEdit(account!.id)}><Icon name="edit" />Editar cuenta</button>{/if}
    {#if card}<button class="btn ghost" onclick={() => openCard(card!)}><Icon name="card" />Datos de la tarjeta</button>{/if}
    <button class="btn" onclick={() => runCommand("import")}><Icon name="upload" />Importar</button>
    <button class="btn" onclick={() => openEntry("transferencia", null, { accountId: accountId || null })}><Icon name="repeat" />Transferir</button>
    <button class="btn" onclick={() => openEntry("ingreso", null, { accountId: accountId || null })}><Icon name="plus" />Ingreso</button>
    <button class="btn primary" onclick={() => openEntry("gasto", null, { accountId: accountId || null })}><Icon name="minus" />Gasto</button>
  {/snippet}
</Topbar>
{#if account && (accountKindOf === "loan" || accountKindOf === "investment")}<AssetPanel accountId={account.id} kind={accountKindOf} />{/if}

<section class="kpis" hidden={off("totales")}>
  <Kpi label={account ? "Saldo de la cuenta" : "Saldo total"} cents={balance} onclick={() => kind = "todos"} hint="Ver todos los movimientos" />
  <Kpi tone="ok" label="Entradas" cents={inflow} onclick={() => kind = "ingresos"} hint="Ver solo las entradas" />
  <Kpi tone="bad" label="Salidas" cents={outflow} onclick={() => kind = "gastos"} hint="Ver solo las salidas" />
</section>

{#if pockets.length}
  <article class="card" aria-label="Cajitas de esta cuenta" hidden={off("cajitas")}>
    <div class="card-h"><h2>Guardado en cajitas · <span class="num">{money(pockets.reduce((s, p) => s + p.balance, 0))}</span></h2>
      <button class="link" onclick={() => go("apartados")}>Ver Apartados</button></div>
    <div class="list">
      {#each pockets as p (p.id)}
        <button class="row clickable pocket-row" onclick={() => go("apartados")}><AccountBadge account={p} size={28} /><span class="grow">{p.name}</span><b class="num">{money(p.balance)}</b></button>
      {/each}
    </div>
  </article>
{/if}

<div class="toolbar">
  <label class="search"><Icon name="search" /><input class="input" type="search" bind:value={search} placeholder="Buscar comercio, producto, categoría o nota" aria-label="Buscar movimientos" /></label>
  <div class="seg" role="group" aria-label="Tipo">
    {#each [["todos", "Todos"], ["gastos", "Gastos"], ["ingresos", "Ingresos"]] as [value, label] (value)}
      <button aria-pressed={kind === value} onclick={() => kind = value as typeof kind}>{label}</button>
    {/each}
  </div>
  <PeriodPicker {range} today={app.today} onchange={setRange} />
  {#if categoryFilter}<button class="chip brand" onclick={() => clearFilter("categoria")} aria-label="Quitar filtro de categoría">{categoryName ?? "Categoría"} <Icon name="x" /></button>{/if}
  <span class="muted" style="margin-left:auto;font-size: var(--text-md)">{visible.length} movimientos · doble clic en monto o categoría para editar</span>
</div>

{#if error}<p class="err" role="alert">{error}</p>{/if}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (a scrollable region must be keyboard-focusable to scroll) -->
<div class="table-wrap" tabindex="0" role="region" aria-labelledby="ledger-cap">
  <table>
    <caption id="ledger-cap" class="sr">Movimientos</caption>
    <thead><tr><th>Comercio</th><th>Categoría</th>{#if !accountId}<th class="hide-narrow">Cuenta</th>{/if}<th class="hide-narrow">Notas</th><th class="r">Monto</th><th class="r"><span class="sr">Acciones</span></th></tr></thead>
    {#each blocks as [key, list] (key)}
      <tbody>
        <tr><th colspan={accountId ? 5 : 6} class="day" scope="rowgroup">{byCategory ? `${key} · ${list.length}` : longDay(key)}<span class="num" class:pos={dayTotal(list) > 0}>{money(dayTotal(list), true)}</span></th></tr>
        {#each list as r (r.id)}
          <tr class="tx" use:opens={() => showEntry(r, app.today, r.wishId ? goalNames.get(r.wishId) : undefined)} oncontextmenu={e => showMenu(e, rowMenu(r))}>
            <td><div class="who"><Merchant mark={entryMark(r)} /><div class="what"><b><button class="edit-name" title="Ver el movimiento" aria-haspopup="dialog">{label(r)}</button></b>{#if r.product}<small title={r.product}>{r.product}</small>{/if}{#if byCategory}<small>{longDay(r.date)}</small>{/if}</div>{#if r.wishId}<span class="chip violet" title="Etiquetado con una meta"><Icon name="star" />{goalNames.get(r.wishId) ?? "Meta"}</span>{/if}</div></td>
            <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the cell is the edit control: Enter or double click) -->
            <td data-edit id="cell-{r.id}-category" tabindex="0" ondblclick={e => pickCategory(r, e.currentTarget)} onkeydown={e => cellKey(e, () => pickCategory(r, e.currentTarget))} title="Doble clic o Enter para cambiar">
              <span class="chip" style="--c:{categoryColor(r.categoryId)}"><span class="dot"></span>{r.categoryName ?? (r.transferAccountId ? "Transferencia" : "Sin categoría")}</span>
            </td>
            {#if !accountId}<td class="hide-narrow muted">{#if r.accountId !== null}<button class="text-link" title="Abrir la cuenta" onclick={() => go(`cuenta-${r.accountId}`)}>{r.accountName}</button>{/if}</td>{/if}
            <td class="hide-narrow muted note">{r.notes}</td>
            <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the cell is the edit control: Enter or double click) -->
            <td class="r amt" class:pos={r.amount > 0} data-edit id="cell-{r.id}-amount" tabindex={isEditing(r.id, "amount") ? undefined : 0} ondblclick={() => startEdit(r.id, "amount")} onkeydown={e => cellKey(e, () => startEdit(r.id, "amount"))} title="Doble clic o Enter para editar">
              {#if editing?.id === r.id && editing?.field === "amount"}
                <input class="input inline num" value={(r.amount / 100).toFixed(2)} inputmode="decimal" aria-label="Monto de {r.payeeName ?? 'movimiento'}" use:focusOnMount
                  onkeydown={e => { if (e.key === "Enter") commitAmount(r, e.currentTarget.value, true); if (e.key === "Escape") { e.preventDefault(); stopEdit(r.id, "amount", true); } }}
                  onblur={e => { if (editing) commitAmount(r, e.currentTarget.value); }} />
              {:else}{money(r.amount, true)}{/if}
            </td>
            <td class="r"><span class="row-actions">
              <button class="btn icon sm ghost" aria-label="Editar {r.payeeName ?? 'movimiento'}" onclick={() => openEntry(entryKind(r), r)}><Icon name="edit" /></button>
              <button class="btn icon sm ghost" aria-label="Eliminar {r.payeeName ?? 'movimiento'}" onclick={() => remove(r)}><Icon name="trash" /></button>
            </span></td>
          </tr>
        {/each}
      </tbody>
    {:else}
      <tbody><tr><td colspan={accountId ? 5 : 6} style="text-align:center;padding:48px" class="muted">{rows.length ? "Sin movimientos con estos filtros." : "Aún no hay movimientos. Agrega el primero con “Gasto” o “Ingreso”."}</td></tr></tbody>
    {/each}
  </table>
</div>

<CategoryPicker bind:this={picker} {groups} />

<style>
  .pocket-row { width: 100%; border-inline: 0; border-bottom: 0; background: none; color: inherit; font: inherit; text-align: left; cursor: pointer; }
  .pocket-row .grow { flex: 1; min-width: 0; }
  .badge-btn { all: unset; cursor: pointer; border-radius: var(--r-panel); }
  .badge-btn:focus-visible { outline: 2px solid var(--brand); outline-offset: 2px; }
</style>
