<script lang="ts">
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { showMenu } from "../lib/contextmenu";
  import { openAccountEdit, openAccountStyle } from "../lib/dialogs.svelte";
  import { accountColor } from "../lib/accounts";
  import { cardLabel } from "../lib/card-number";
  import { dayMonth, dayNumber, isoDay, money, parseDay } from "../lib/format";
  import { origins, sourceOf } from "../lib/pockets";
  import { parseCents } from "../lib/quick-parse";
  import { remember, toast } from "../lib/undo.svelte";
  import { off, viewIs } from "../lib/views.svelte";
  import AccountBadge from "../components/AccountBadge.svelte";
  import Icon from "../components/Icon.svelte";
  import Topbar from "../components/Topbar.svelte";

  type Account = api.AccountOverview;
  let pockets = $derived(app.accounts.filter(a => a.pocketOf !== null && !a.closed));
  let holders = $derived(app.accounts.filter(a => a.pocketOf === null && !a.closed));
  let byBalance = $derived(viewIs("saldo"));
  let richest = $derived(Math.max(1, ...pockets.map(p => p.balance)));
  // "Por saldo" puts every cajita in one list, the fullest first; otherwise they go under the account that holds them.
  let groups = $derived<{ holder: Account | null; list: Account[] }[]>((byBalance
    ? [{ holder: null, list: pockets.toSorted((a, b) => b.balance - a.balance) }]
    : app.accounts.map(holder => ({ holder, list: pockets.filter(p => p.pocketOf === holder.id) }))).filter(g => g.list.length));
  const sum = (list: Account[]) => list.reduce((s, a) => s + a.balance, 0);

  let dialog: HTMLDialogElement;
  // `move` is the cajita getting or giving money; without it the dialog creates a new one.
  let move = $state<{ pocket: Account; out: boolean } | null>(null);
  let name = $state(""), amount = $state(""), holderId = $state(0);
  // The other side of the money: where it comes from, or where it goes when taking it out.
  let otherId = $state(0);
  let history = $state<Record<number, api.EntryRow[]>>({});
  $effect(() => {
    void app.version;
    Promise.all(pockets.map(async p => [p.id, (await api.entries({ accountId: p.id, limit: 500 })).rows] as const))
      .then(rows => history = Object.fromEntries(rows)).catch(e => toast(String(e)));
  });
  const label = (id: number | null) => { const a = app.accounts.find(x => x.id === id); return a ? cardLabel(a.name, a.lastFour) : ""; };
  const tint = (a: Account) => accountColor(a.color) ?? "var(--brand)";
  const fromsOf = (p: Account) => origins(history[p.id] ?? []);
  // What the dialog is about to do, so the result is seen before confirming.
  let preview = $derived.by(() => {
    const cents = parseCents(amount) ?? 0, other = app.accounts.find(a => a.id === otherId);
    if (!other || cents <= 0) return null;
    const out = move?.out ?? false, pocket = move?.pocket.balance ?? 0;
    return { other: cardLabel(other.name, other.lastFour), otherAfter: other.balance + (out ? cents : -cents), pocketAfter: pocket + (out ? -cents : cents) };
  });
  const menu = (e: MouseEvent, p: Account) => showMenu(e, [
    ["Editar…", () => openAccountEdit(p.id)], ["Color e icono…", () => openAccountStyle(p.id)], ["Ver movimientos", () => go(`cuenta-${p.id}`)], null,
    ["Quitar cajita", () => p.balance ? toast("Saca primero el dinero de la cajita") : void remove(p)],
  ]);
  const when = (iso: string) => `${dayNumber(parseDay(iso))} ${dayMonth(parseDay(iso))}`;
  let error = $state(""), busy = $state(false);

  function open(next: typeof move, holder?: number) {
    move = next; name = ""; amount = ""; error = "";
    holderId = holder ?? holders[0]?.id ?? 0;
    otherId = next ? next.pocket.pocketOf! : holderId;
    dialog.showModal();
  }
  const transfer = (from: number, to: number, cents: number, notes: string) =>
    api.saveTransfer(null, { from, to, amount: cents, date: isoDay(app.today), notes, categoryId: null });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    const cents = amount.trim() ? parseCents(amount) : 0;
    if (!move && !name.trim()) { error = "Ponle un nombre, por ejemplo “Ahorro”"; return; }
    if (cents === null || cents < 0 || (move && !cents)) { error = "Escribe un monto mayor a cero, por ejemplo 1,250.50"; return; }
    busy = true; error = "";
    try {
      if (move) {
        const { pocket, out } = move;
        const row = await transfer(out ? pocket.id : otherId, out ? otherId : pocket.id, cents, out ? "Retiro de cajita" : "Apartado");
        remember(`${out ? "Sacaste" : "Apartaste"} ${money(cents)} ${out ? "de" : "en"} ${pocket.name}`, () => api.deleteEntry(row.id).then(refresh));
      } else {
        const id = await api.createPocket(holderId, name.trim());
        if (cents) await transfer(otherId, id, cents, "Apartado");
        toast(`Creaste la cajita “${name.trim()}”`);
      }
      dialog.close();
      await refresh();
    } catch (cause) { error = String(cause); await refresh(); } finally { busy = false; }
  }
  async function remove(p: Account) {
    try { await api.removePocket(p.id); toast(`Quitaste la cajita “${p.name}”`); await refresh(); }
    catch (e) { toast(String(e)); }
  }
</script>

<Topbar title="Apartados" sub="Dinero que guardas y no piensas tocar">
  {#snippet actions()}<button class="btn primary" disabled={!holders.length} onclick={() => open(null)}><Icon name="plus" />Nueva cajita</button>{/snippet}
</Topbar>

{#if pockets.length}
  <section class="hero card" hidden={off("totales")}>
    <span class="muted">Tienes guardado</span>
    <b class="total num">{money(sum(pockets))}</b>
    <span class="muted">en {pockets.length} cajita{pockets.length === 1 ? "" : "s"} · no cuenta como dinero para gastar</span>
    {#if pockets.filter(p => p.balance > 0).length > 1}
      <div class="split" role="img" aria-label="Cómo se reparte lo guardado">
        {#each pockets.filter(p => p.balance > 0) as p (p.id)}<span style="flex:{p.balance};--c:{tint(p)}" title="{p.name}: {money(p.balance)}"></span>{/each}
      </div>
    {/if}
  </section>
{/if}

{#each groups as g (g.holder?.id ?? 0)}
  {@const holder = g.holder}
  <section class="group" aria-label={holder ? `Guardado en ${holder.name}` : "Todas las cajitas"}>
    {#if holder}<header>
      <h2>Guardado en <button class="text-link" onclick={() => go(`cuenta-${holder.id}`)}>{cardLabel(holder.name, holder.lastFour)}</button></h2>
      <span class="muted"><b class="num">{money(sum(g.list))}</b> apartado · <b class="num">{money(holder.balance)}</b> libre</span>
    </header>{/if}
    <div class="grid">
      {#each g.list as p (p.id)}
        {@const froms = fromsOf(p)}
        <article class="card pocket" aria-label={p.name} oncontextmenu={e => menu(e, p)}>
          <div class="top">
            <AccountBadge account={p} size={40} />
            <div class="grow"><h3>{p.name}</h3><p class="muted">{label(p.pocketOf)}</p></div>
            <button class="btn icon sm ghost" aria-label="Opciones de {p.name}" onclick={e => menu(e, p)}><Icon name="edit" /></button>
          </div>
          <b class="balance num">{money(p.balance)}</b>
          {#if byBalance}<div class="bar" style="--c:{tint(p)}" aria-hidden="true"><span style="width:{Math.max(0, p.balance) / richest * 100}%"></span></div>{/if}
          <p class="froms muted">{#if froms.length}Salió de {#each froms as [source, cents], i (source)}{i ? " · " : ""}{source} <b class="num">{money(cents)}</b>{/each}{:else}Vacía. Aparta algo para empezar.{/if}</p>
          <div class="actions">
            <button class="btn sm primary" onclick={() => open({ pocket: p, out: false })}><Icon name="plus" />Apartar</button>
            <button class="btn sm" disabled={p.balance <= 0} onclick={() => open({ pocket: p, out: true })}>Sacar</button>
          </div>
          {#if history[p.id]?.length && !off("historial")}
            <details>
              <summary>Historial ({history[p.id].length})</summary>
              <ul>
                {#each history[p.id] as r (r.id)}
                  <li><span>{when(r.date)} · {r.amount > 0 ? "desde" : "hacia"} {sourceOf(r)}</span><b class="num" class:pos={r.amount > 0}>{money(r.amount, true)}</b></li>
                {/each}
              </ul>
            </details>
          {/if}
        </article>
      {/each}
    </div>
  </section>
{:else}
  <article class="card empty">
    <Icon name="piggy" />
    <h2>Aún no tienes cajitas</h2>
    <p class="muted">Crea una dentro de tu tarjeta o cuenta y guarda ahí lo que no quieras gastar.</p>
    <button class="btn primary" disabled={!holders.length} onclick={() => open(null)}><Icon name="plus" />Crear mi primera cajita</button>
  </article>
{/each}

<dialog bind:this={dialog} aria-labelledby="pocket-title">
  <form novalidate onsubmit={save}>
    <div class="dlg-h"><div>
        <h2 id="pocket-title">{move ? `${move.out ? "Sacar de" : "Apartar en"} ${move.pocket.name}` : "Nueva cajita"}</h2>
        <p>Solo se registra aquí; mueve el dinero también en tu banco.</p></div>
      <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      {#if !move}
        <!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
        <label class="field">Nombre<input class="input" bind:value={name} placeholder="Ahorro" autofocus /></label>
        <label class="field">¿Dónde se guarda?<select class="input" bind:value={holderId} onchange={() => otherId = holderId}>{#each holders as a (a.id)}<option value={a.id}>{cardLabel(a.name, a.lastFour)} · {money(a.balance)}</option>{/each}</select></label>
      {/if}
      <label class="field">{move?.out ? "¿A dónde va el dinero?" : "¿De dónde sale?"}
        <select class="input" bind:value={otherId}>{#each holders as a (a.id)}<option value={a.id}>{cardLabel(a.name, a.lastFour)} · {money(a.balance)}</option>{/each}</select></label>
      <label class="field">{move ? "¿Cuánto?" : "¿Cuánto apartas ahora?"}<input class="input num" bind:value={amount} inputmode="decimal" placeholder={move ? "900" : "Opcional"} /></label>
      {#if move?.out}<button class="btn sm ghost all" type="button" onclick={() => amount = (move!.pocket.balance / 100).toFixed(2)}>Sacar todo ({money(move.pocket.balance)})</button>{/if}
      {#if preview}
        <p class="preview" role="status">En la cajita quedarán <b class="num" class:neg={preview.pocketAfter < 0}>{money(preview.pocketAfter)}</b> y en {preview.other} <b class="num" class:neg={preview.otherAfter < 0}>{money(preview.otherAfter)}</b>.</p>
      {/if}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    <div class="dlg-f">
      <button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button>
      <button class="btn primary" disabled={busy}>{move ? (move.out ? "Sacar" : "Apartar") : "Crear"}</button></div>
  </form>
</dialog>

<style>
  .hero { display: grid; gap: var(--space-1); }
  .total { font-size: 2.6rem; line-height: 1.1; }
  .split { display: flex; gap: 3px; height: 10px; margin-top: var(--space-3); border-radius: 99px; overflow: hidden; }
  .split span { background: var(--c); min-width: 6px; }
  .group { display: grid; gap: var(--space-3); }
  .group header { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: baseline; gap: var(--space-2); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr)); gap: var(--space-4); align-items: start; }
  .pocket { display: grid; gap: var(--space-3); }
  :global([data-size="s"]) .grid { grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr)); }
  :global([data-size="l"]) .grid { grid-template-columns: repeat(auto-fill, minmax(min(100%, 27rem), 1fr)); }
  /* One cajita per line: who, how much, the buttons; what does not fit goes to the next line. */
  :global(:is([data-view="lista"], [data-view="saldo"])) .grid { grid-template-columns: minmax(0, 1fr); gap: var(--space-2); }
  :global(:is([data-view="lista"], [data-view="saldo"])) .pocket { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2) var(--space-4); padding: var(--space-3) var(--space-4); }
  :global(:is([data-view="lista"], [data-view="saldo"])) .pocket > .top { flex: 1 1 220px; min-width: 0; }
  :global(:is([data-view="lista"], [data-view="saldo"])) .pocket > .balance { font-size: var(--text-lg); }
  :global(:is([data-view="lista"], [data-view="saldo"])) .pocket > :is(.froms, .bar, details) { flex: 1 1 100%; order: 1; }
  .top { display: flex; align-items: center; gap: var(--space-3); }
  .top .grow { flex: 1; min-width: 0; }
  h3 { font-size: var(--text-lg); overflow-wrap: anywhere; }
  .top p { font-size: var(--text-sm); }
  .balance { font-size: 2rem; line-height: 1.1; }
  .froms { font-size: var(--text-sm); }
  .froms b { color: var(--ink); }
  .actions { display: grid; grid-template-columns: 1fr 1fr; gap: var(--space-2); }
  .actions .btn { justify-content: center; }
  details { font-size: var(--text-sm); border-top: 1px solid var(--border); padding-top: var(--space-2); }
  summary { cursor: pointer; color: var(--muted); }
  ul { list-style: none; margin: var(--space-2) 0 0; padding: 0; display: grid; gap: var(--space-2); max-height: 12rem; overflow: auto; }
  li { display: flex; justify-content: space-between; gap: var(--space-3); }
  .empty { display: grid; justify-items: center; gap: var(--space-3); text-align: center; padding-block: var(--space-8); }
  .empty :global(svg.i) { width: 48px; height: 48px; color: var(--brand); }
  .preview { font-size: var(--text-md); padding: var(--space-2) var(--space-3); border-radius: var(--r-control); background: var(--surface-2); }
  .all { justify-self: start; }
</style>
