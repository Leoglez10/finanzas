<script lang="ts">
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { categoryColor, money, monthKey, monthTitle, shiftMonth, monthDate } from "../lib/format";
  import { remember, toast } from "../lib/undo.svelte";
  import { off, viewIs } from "../lib/views.svelte";
  import { showMenu } from "../lib/contextmenu";
  import BudgetSuggestions from "../components/BudgetSuggestions.svelte";
  import CategoryDialog, { type Target } from "../components/CategoryDialog.svelte";
  import Icon from "../components/Icon.svelte";
  import Money from "../components/Money.svelte";
  import Topbar from "../components/Topbar.svelte";

  let month = $state(monthKey(app.today));
  let view = $state<api.BudgetView | null>(null);
  let previous = $state<api.BudgetView | null>(null);
  let suggestion = $state<api.BudgetSuggestion | null>(null);
  let error = $state("");

  $effect(() => {
    void app.version; const m = month;
    // Only the month in course has something to suggest.
    Promise.all([api.budget(m), api.budget(shiftMonth(m, -1)), m === monthKey(app.today) ? api.suggestBudget() : null]).then(([v, p, s]) => { if (m === month) { view = v; previous = p; suggestion = s; error = ""; } }).catch(e => error = String(e));
  });

  let editing = $state<Target | null>(null);
  let hiddenOnes = $derived(view?.groups.flatMap(g => g.categories.filter(c => c.hidden)) ?? []);
  async function unhide(c: api.BudgetCategory) {
    try { await api.changeCategory(c.id, null, false); remember(`“${c.name}” está de vuelta`, () => api.changeCategory(c.id, null, true).then(refresh)); await refresh(); } catch (e) { toast(String(e)); }
  }
  const edit = (c: api.BudgetCategory) => editing = { kind: "category", id: c.id, name: c.name };

  type Change = { id: number; before: number; after: number };
  const visible = (g: { categories: api.BudgetCategory[] }) => g.categories.filter(c => !c.hidden);
  const spentOn = (c: api.BudgetCategory) => Math.max(0, -c.activity);
  const sum = (list: api.BudgetCategory[], of: (c: api.BudgetCategory) => number) => list.reduce((s, c) => s + of(c), 0);
  let expenseGroups = $derived(view?.groups.filter(g => !g.isIncome && visible(g).length) ?? []);
  let incomeGroups = $derived(view?.groups.filter(g => g.isIncome && visible(g).length) ?? []);
  let rows = $derived(expenseGroups.flatMap(visible));
  // Hidden ones too: their money is still set aside.
  let rowsAll = $derived(view?.groups.filter(g => !g.isIncome).flatMap(g => g.categories) ?? []);
  // "Por gasto" drops the groups: one list, what took the most money first.
  let shown = $derived(viewIs("gasto") && rows.length
    ? [{ id: 0, name: "De mayor a menor gasto", categories: rows.toSorted((a, b) => spentOn(b) - spentOn(a) || b.budgeted - a.budgeted) }] : expenseGroups);
  let uncovered = $derived(rows.filter(c => c.available < 0).map(c => ({ id: c.id, before: c.budgeted, after: c.budgeted - c.available })));
  let missing = $derived(sum(rows, c => Math.max(0, -c.available)));
  // What is really free: without what the categories hold and what is owed or due in none of them yet.
  let free = $derived(!view ? 0 : suggestion ? suggestion.free : view.toBudget);
  let inCategories = $derived(sum(rowsAll, c => Math.max(0, c.available)));
  let toSetAside = $derived(view ? Math.max(0, view.cash - inCategories - free) : 0);
  const part = (cents: number) => Math.max(0, Math.min(100, cents / Math.max(1, view?.cash ?? 0) * 100));
  let isPast = $derived(month < monthKey(app.today));
  // Copying a month without a budget would only erase this one.
  let copyable = $derived.by(() => {
    const amounts = new Map((previous?.groups ?? []).flatMap(g => g.categories).map(c => [c.id, c.budgeted]));
    if (!rows.some(c => amounts.get(c.id))) return [];
    return rows.filter(c => amounts.has(c.id) && amounts.get(c.id) !== c.budgeted).map(c => ({ id: c.id, before: c.budgeted, after: amounts.get(c.id)! }));
  });
  let outside = $derived(app.cards.filter(c => app.accounts.some(a => a.id === c.accountId && a.offBudget && !a.closed)).map(c => c.name));

  // Spent out of what the category had: this month's money plus what was left from before.
  const share = (c: api.BudgetCategory) => { const had = c.available + spentOn(c); return had > 0 ? spentOn(c) / had : spentOn(c) ? 2 : 0; };
  const idle = (c: api.BudgetCategory) => !c.budgeted && !c.activity && !c.available && !c.onCard;
  // Categories without money or movements wait behind a button, unless there is nothing else.
  let showIdle = $state(false);
  let idleCount = $derived(rows.filter(idle).length);
  let folded = $derived(!showIdle && idleCount > 0 && idleCount < rows.length);
  let listed = $derived(shown.map(g => ({ ...g, list: visible(g).filter(c => !folded || !idle(c)) })).filter(g => g.list.length));
  const status = (c: api.BudgetCategory): [string, string] => {
    const percent = ` · ${(share(c) * 100).toFixed(0)}%`;
    if (c.available < 0) return ["bad", c.available + spentOn(c) > 0 ? `Excedido${percent}` : "Sin presupuesto"];
    if (!c.budgeted && !c.activity && !c.available) return ["", ""];
    if (!c.budgeted && !spentOn(c)) return ["", "Quedó de antes"];
    return share(c) >= 0.9 ? ["warn", `Casi al límite${percent}`] : ["ok", `En camino${percent}`];
  };
  const monthName = (m: number) => monthDate(m).toLocaleDateString("es-MX", { month: "long" });
  const plain = (cents: number) => (cents / 100).toFixed(2);
  const shownIn = (c: api.BudgetCategory) => c.budgeted ? plain(c.budgeted) : "";

  async function assign(c: api.BudgetCategory, input: HTMLInputElement) {
    const before = c.budgeted, m = month;
    try {
      const result = await api.assignBudget(m, c.id, input.value.trim() || "0");
      if (result === null) { toast("Escribe un monto válido: 800, +100, -50 o 550*2"); input.value = shownIn(c); return; }
      if (result === before) input.value = shownIn(c);
      else remember(`${c.name}: ${money(result)} asignados`, () => api.assignBudget(m, c.id, plain(before)).then(refresh));
      await refresh();
    } catch (e) { toast(String(e)); }
  }
  async function apply(changes: Change[], message: string) {
    const m = month;
    try {
      for (const c of changes) await api.assignBudget(m, c.id, plain(c.after));
      remember(message, async () => { for (const c of changes) await api.assignBudget(m, c.id, plain(c.before)); await refresh(); });
      await refresh();
    } catch (e) { toast(String(e)); }
  }
  function keys(e: KeyboardEvent & { currentTarget: HTMLInputElement }, c: api.BudgetCategory) {
    const input = e.currentTarget;
    if (e.key === "Escape") { input.value = shownIn(c); input.blur(); }
    if (e.key !== "Enter") return;
    // Leaving the field saves it; Enter goes on to the next category.
    const all = [...document.querySelectorAll<HTMLInputElement>(".budget-row input")], next = all[all.indexOf(input) + 1];
    if (next) next.focus(); else input.blur();
  }
</script>

<Topbar title={monthTitle(month)} sub="Presupuesto">
  {#snippet lead()}
    <div class="month">
      <button class="btn icon" aria-label="Mes anterior" onclick={() => month = shiftMonth(month, -1)}><Icon name="left" /></button>
      <button class="btn icon" aria-label="Mes siguiente" onclick={() => month = shiftMonth(month, 1)}><Icon name="right" /></button>
      {#if month !== monthKey(app.today)}<button class="btn" onclick={() => month = monthKey(app.today)}><Icon name="cal" />Este mes</button>{/if}
    </div>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if view}
  <article class="card hero" hidden={off("totales")}>
    <div class="top">
      <div>
        <p class="label">{free >= 0 ? isPast ? "Quedó sin asignar" : "Libre de verdad" : view.toBudget < 0 ? "Asignaste de más" : "Te falta"}</p>
        <Money cents={Math.abs(free)} />
        <p class="note">{view.toBudget < 0 ? "Tus categorías suman más que el dinero que tienes. Baja alguna." : free < 0 ? "Lo que debes y lo que vence este mes es más de lo que tienes." : suggestion ? "Después de tus categorías, tus deudas y lo que vence este mes." : "Después de lo que tienes en categorías."}</p>
      </div>
      {#if copyable.length}<button class="btn" onclick={() => apply(copyable, `Copiado de ${monthName(shiftMonth(month, -1))}: ${copyable.length} ${copyable.length === 1 ? "categoría" : "categorías"}`)}><Icon name="repeat" />Copiar de {monthName(shiftMonth(month, -1))}</button>{/if}
    </div>
    <div class="flow" role="img" aria-label="{part(inCategories).toFixed(0)}% de tu dinero está en categorías y {part(toSetAside).toFixed(0)}% falta por apartar"><span style="width:{part(inCategories)}%;background:var(--brand)"></span><span style="width:{part(toSetAside)}%;background:var(--warn)"></span></div>
    <div class="legend">
      <div><p>{isPast ? "Tenías al cierre" : "Tienes"}</p><b class="num">{money(view.cash)}</b></div>
      <div><p><i style="background:var(--brand)"></i>En categorías</p><b class="num">{money(inCategories)}</b></div>
      {#if suggestion}<div><p><i style="background:var(--warn)"></i>Deudas y pagos por apartar</p><b class="num">{money(toSetAside)}</b></div>{/if}
    </div>
    {#if missing > 0}
      <div class="alert"><Icon name="alert" /><p><b>Gastaste {money(missing)} más de lo que asignaste.</b> Si no lo cubres, se resta de lo disponible en {monthName(shiftMonth(month, 1))}.</p>
        {#if view.toBudget >= missing}<button class="btn" onclick={() => apply(uncovered, `Cubriste ${money(missing)}`)}><Icon name="check" />Cubrir todo</button>{/if}</div>
    {/if}
  </article>

  {#if suggestion}
    <BudgetSuggestions {suggestion} toBudget={view.toBudget} title="Sugerencias para {monthName(month)}" hidden={off("sugerencias")} onapply={changes => apply(changes, `Apartaste ${money(changes.reduce((s, c) => s + c.after - c.before, 0))}`)} />
  {/if}

  <article class="card budget">
    <div class="card-h"><h2>Categorías</h2><p class="muted hint"><span class="unassigned" class:neg={view.toBudget < 0}>Por asignar: <b class="num">{money(view.toBudget)}</b></span> · Puedes escribir <b>+100</b>, <b>-50</b> o <b>550*2</b>. Enter guarda y pasa a la siguiente.</p><button class="btn sm" onclick={() => { showIdle = true; editing = { kind: "new" }; }}><Icon name="plus" />Categoría</button></div>
    <div class="budget-row head"><span>Categoría</span><span class="hide-narrow">Progreso</span><span class="r">Asignado</span><span class="r hide-narrow">Gastado</span><span class="r">Disponible</span></div>
    {#each listed as g (g.id)}
      {@const list = visible(g)}
      <div class="budget-row group"><span class="name">{g.name}{#if g.id}<button class="btn icon sm ghost" title="Cambiar nombre del grupo" aria-label="Editar grupo {g.name}" onclick={() => editing = { kind: "group", id: g.id, name: g.name }}><Icon name="edit" /></button>{/if}</span><span class="hide-narrow progress-gap"></span><span class="r num" data-label="Asignado">{money(sum(list, c => c.budgeted))}</span><span class="r num hide-narrow" data-label="Gastado">{money(sum(list, spentOn))}</span><span class="r num" data-label="Disponible">{money(sum(list, c => c.available))}</span></div>
      {#each g.list as c (c.id)}
        <div class="budget-row" class:idle={idle(c)} role="group" aria-label={c.name} style="--c:{categoryColor(c.id)}" oncontextmenu={e => showMenu(e, [["Editar…", () => edit(c)], ["Ver sus movimientos", () => go(`movimientos?mes=${month}&categoria=${c.id}`)]])}>
          <span class="name"><i></i><button class="text-link" title="Ver sus movimientos de este mes" onclick={() => go(`movimientos?mes=${month}&categoria=${c.id}`)}>{c.name}</button><button class="btn icon sm ghost" title="Editar categoría" aria-label="Editar {c.name}" onclick={() => edit(c)}><Icon name="edit" /></button></span>
          <span class="hide-narrow progress">
            {#if !idle(c)}
              {@const [tone, label] = status(c)}
              {#if label}<span class="bar"><span style="width:{Math.min(100, share(c) * 100)}%"></span></span>{/if}
              <span class="state">{#if label}<span class="chip {tone}">{label}</span>{/if}{#if c.onCard}<span class="muted card-spent" title="Cuenta cuando pagas la tarjeta">{money(c.onCard)} con tarjeta</span>{/if}{#if c.available < 0}<button class="link" aria-label="Cubrir {money(-c.available)} de {c.name}" onclick={() => apply([{ id: c.id, before: c.budgeted, after: c.budgeted - c.available }], `${c.name}: cubriste ${money(-c.available)}`)}>Cubrir {money(-c.available)}</button>{/if}</span>
            {/if}
          </span>
          <div data-label="Asignado">{#key c.budgeted}
            <input class="input num" value={shownIn(c)} placeholder="0.00" inputmode="decimal" aria-label="Asignado a {c.name}" onfocus={e => e.currentTarget.select()} onkeydown={e => keys(e, c)} onchange={e => assign(c, e.currentTarget)} />
          {/key}</div>
          <span class="num r hide-narrow" data-label="Gastado" class:muted={!c.activity}>{money(spentOn(c))}</span>
          <b class="num r" data-label="Disponible" class:neg={c.available < 0} class:pos={c.available > 0} class:muted={!c.available}>{money(c.available)}</b>
        </div>
      {/each}
    {:else}
      <p class="muted" style="padding:12px 6px">Aún no tienes categorías de gasto.</p>
    {/each}
    {#if !showIdle ? folded : idleCount > 0 && idleCount < rows.length}<p class="fold"><button class="link" aria-expanded={showIdle} onclick={() => showIdle = !showIdle}>{showIdle ? "Ocultar las que no usaste este mes" : `Mostrar ${idleCount} sin uso este mes`}</button></p>{/if}
    {#if hiddenOnes.length}
      <details class="hidden-ones"><summary>Ocultas · {hiddenOnes.length}</summary>
        <div class="list">{#each hiddenOnes as c (c.id)}<div class="row"><span class="grow">{c.name}</span><button class="btn sm" aria-label="Mostrar {c.name}" onclick={() => unhide(c)}>Mostrar</button></div>{/each}</div>
      </details>
    {/if}
  </article>

  {#if incomeGroups.length || view.uncategorizedIncome}
    <article class="card" hidden={off("ingresos")}>
      <div class="card-h"><h2>Ingresos</h2><b class="num pos total">{money(view.income)}</b></div>
      <div class="list">
        {#each incomeGroups.flatMap(visible).filter(c => c.activity) as c (c.id)}
          <div class="row"><div class="grow"><p class="title"><button class="text-link" title="Ver sus movimientos de este mes" onclick={() => go(`movimientos?mes=${month}&categoria=${c.id}`)}>{c.name}</button></p></div><b class="num" class:pos={c.activity > 0}>{money(c.activity)}</b><button class="btn icon sm ghost" title="Editar categoría" aria-label="Editar {c.name}" onclick={() => edit(c)}><Icon name="edit" /></button></div>
        {/each}
        {#if view.uncategorizedIncome}
          <div class="row"><div class="grow"><p class="title">Sin categoría</p><p class="meta">Ya está en tu dinero. Si es un ingreso tuyo, ponle categoría.</p></div><b class="num muted">{money(view.uncategorizedIncome)}</b><button class="btn sm ghost" onclick={() => go(`movimientos?mes=${month}&tipo=ingresos`)}>Revisar</button></div>
        {/if}
        {#if !view.income && !view.uncategorizedIncome}<p class="muted">Sin ingresos este mes.</p>{/if}
      </div>
    </article>
  {/if}
  {#if outside.length}<p class="muted hint">Las compras con {outside.join(", ")} se ven como “con tarjeta” y no gastan tu presupuesto. Al pagar, elige en la transferencia la categoría donde apartaste el dinero, por ejemplo Deudas.</p>{/if}
{/if}

{#if editing}<CategoryDialog target={editing} groups={view?.groups ?? []} onclose={() => editing = null} />{/if}

<style>
  .hidden-ones { padding: var(--space-3) 6px 0; }
  .hidden-ones summary { cursor: pointer; color: var(--muted); }
  .flow { background: var(--border); }
  .card-h :is(.hint, .total) { margin-left: auto; }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-4); flex-wrap: wrap; }
  .alert { display: flex; align-items: center; gap: var(--space-3); margin-top: var(--space-4); padding: var(--space-3); border: 1px solid var(--border); border-radius: var(--r-control); }
  .alert p { flex: 1; min-width: 200px; }
  .alert > :global(svg) { color: var(--warn); flex: none; }
  .card-spent { font-size: var(--text-sm); }
  .fold { padding: var(--space-3) 6px 0; }
  .hint { font-size: var(--text-md); }
  .r { text-align: right; }
  .progress { display: grid; gap: var(--space-1); }
  .state { display: flex; align-items: center; gap: var(--space-2); flex-wrap: wrap; }
  .idle .name { color: var(--muted); font-weight: 500; }
  .idle .name i { opacity: .4; }
</style>
