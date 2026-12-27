<script lang="ts">
  import { tick } from "svelte";
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { openAccountEdit, openCard, openCardAccount } from "../lib/dialogs.svelte";
  import { accountColor } from "../lib/accounts";
  import { cardLabel, parseLastFour } from "../lib/card-number";
  import { accountKind, familyCardItems, personalCardItems, plasticColor, type AccountKind } from "../lib/cards";
  import { duplicateCard, validateFamilyAlias } from "../lib/family";
  import { money } from "../lib/format";
  import { remember, toast } from "../lib/undo.svelte";
  import { off } from "../lib/views.svelte";
  import AccountBadge from "../components/AccountBadge.svelte";
  import Icon from "../components/Icon.svelte";
  import Merchant from "../components/Merchant.svelte";
  import { markOf } from "../lib/marks";
  import Topbar from "../components/Topbar.svelte";

  type Member = { member: api.FamilyMember; details: api.FamilyDetails };
  let family = $state<Member[]>([]);
  let schedules = $state<api.ScheduleView[]>([]);
  let entries = $state<api.EntryRow[]>([]);
  let loading = $state(true), error = $state("");
  let selected = $state("");
  // Family writes do not always bump the data version before the next poll.
  let revision = $state(0);

  $effect(() => {
    void app.version; void revision;
    let active = true;
    Promise.all([
      api.familyMembers().then(rows => Promise.all(rows.map(async member => ({ member, details: await api.familyDetails(member.id) })))),
      api.schedules(),
    ]).then(([rows, list]) => { if (active) { family = rows; schedules = list; loading = false; error = ""; } })
      .catch(e => { if (active) { error = String(e); loading = false; } });
    return () => { active = false; };
  });

  type Tile = {
    key: string; kind: AccountKind | "family"; name: string; lastFour?: string | null; color: string;
    account: api.AccountOverview | null; debt: api.DebtView | null; familyCard: api.FamilyCard | null; owner: string;
  };
  const KINDS = { credit: "Crédito", "credit-pending": "Crédito · faltan datos", debit: "Débito", wallet: "Efectivo", family: "", hidden: "", other: "" };

  let accounts = $derived(app.accounts.filter(a => !a.closed).map((account): Tile => {
    const debt = app.cards.find(c => c.accountId === account.id) ?? null;
    const kind = accountKind(account, !!debt, app.debit[account.id]);
    return { key: `p:${account.id}`, kind, name: account.name, lastFour: account.lastFour, owner: KINDS[kind],
      color: plasticColor(account.name, accountColor(account.color)), account, debt, familyCard: null };
  }));
  let theirs = $derived(family.flatMap(({ member, details }) => details.cards.filter(card => !card.cash).map((card): Tile => ({
    key: `f:${card.id}`, kind: "family", name: card.alias, lastFour: card.lastFour, owner: member.name,
    color: plasticColor(card.alias, null), account: null, debt: null, familyCard: card,
  }))));
  let plastics = $derived([...accounts.filter(a => a.kind === "credit" || a.kind === "credit-pending" || a.kind === "debit"), ...theirs]);
  let wallets = $derived(accounts.filter(a => a.kind === "wallet"));
  let hidden = $derived(accounts.filter(a => a.kind === "hidden"));
  let cards = $derived([...plastics, ...wallets]);
  let card = $derived(cards.find(c => c.key === selected) ?? cards[0]);
  let accountId = $derived(card?.account?.id);

  $effect(() => {
    const id = accountId; void app.version;
    entries = [];
    if (id === undefined) return;
    let active = true;
    api.entries({ accountId: id, limit: 50 }).then(result => { if (active) entries = result.rows; })
      .catch(e => { if (active) error = String(e); });
    return () => { active = false; };
  });

  let personal = $derived(accountId === undefined ? null : personalCardItems(accountId, schedules, entries));
  let external = $derived.by(() => {
    const owned = card?.familyCard;
    const details = family.find(f => f.member.id === owned?.memberId)?.details;
    return owned && details ? familyCardItems(owned, details) : null;
  });

  // Both lists share one row shape.
  let subscriptions = $derived(personal
    ? personal.subscriptions.map(s => ({ id: s.schedule.id, name: s.schedule.name, meta: s.nextDate ? `Próximo cobro: ${date(s.nextDate)}` : "Sin próximo cobro", amount: -s.schedule.amount }))
    : (external?.subscriptions ?? []).map(s => ({ id: s.id, name: s.name, meta: s.nextDate ? `Próximo cobro: ${date(s.nextDate)}` : "Sin próximo cobro", amount: s.amount })));
  let charges = $derived(personal
    ? personal.charges.map(e => ({ id: e.id, name: e.transferAccount ? `Transferencia a ${e.transferAccount}` : e.payeeName ?? (e.notes || "Gasto"), meta: [date(e.date), e.categoryName].filter(Boolean).join(" · "), amount: -e.amount }))
    : (external?.charges ?? []).map(c => ({ id: c.id, name: c.name, meta: date(c.date), amount: c.amount })));
  let plans = $derived(card?.debt?.installments.filter(p => p.left > 0) ?? []);

  function date(iso: string) { return iso.split("-").reverse().join("/"); }

  let dialog = $state<HTMLDialogElement>();
  // The dialog edits either a family card or the digits of one of my debit cards.
  let debitAccount = $state<api.AccountOverview | null>(null);
  let memberId = $state(0), editing = $state<api.FamilyCard | null>(null);
  let alias = $state(""), lastFour = $state(""), formError = $state(""), busy = $state(false);

  function openFamilyCard(card: api.FamilyCard | null) {
    debitAccount = null; editing = card; memberId = card?.memberId ?? family[0]?.member.id ?? 0;
    alias = card?.alias ?? ""; lastFour = card?.lastFour ?? ""; formError = "";
    dialog?.showModal();
  }
  function openDigits(tile: Tile) {
    selected = tile.key; debitAccount = tile.account; editing = null; lastFour = tile.lastFour ?? ""; formError = "";
    dialog?.showModal();
  }
  async function closed() {
    await tick();
    // WebKit keeps painting the caret of the closed dialog input over the page.
    getSelection()?.removeAllRanges();
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    busy = true; formError = "";
    try {
      const digits = parseLastFour(lastFour);
      if (debitAccount) {
        if (!digits) throw new Error("Escribe los últimos 4 dígitos.");
        await api.setDebitCard(debitAccount.id, digits);
      } else {
        const siblings = family.find(f => f.member.id === memberId)?.details.cards ?? [];
        const label = validateFamilyAlias(alias, siblings, editing?.id);
        const saved = editing
          ? await api.updateFamilyCard(memberId, editing.id, label, digits)
          : await api.addFamilyCard(memberId, label, digits);
        selected = `f:${saved.id}`; revision += 1;
      }
      dialog?.close();
      await refresh();
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      formError = message.includes("UNIQUE constraint failed") ? duplicateCard : message;
    } finally { busy = false; }
  }

  const toCredit = (tile: Tile) => openCard(null, tile.account!.id, tile.lastFour ?? "");

  async function mark(id: number, value: string | null) {
    try { await api.setDebitCard(id, value); await refresh(); } catch (e) { toast(String(e)); }
  }

  async function remove() {
    if (!card || busy) return;
    const { account, debt, familyCard, name } = card;
    busy = true;
    try {
      if (familyCard) {
        await api.deleteFamilyCard(familyCard.memberId, familyCard.id);
        remember(`Eliminaste la tarjeta «${name}»`, () => api.addFamilyCard(familyCard.memberId, familyCard.alias, familyCard.lastFour ?? null).then(() => { revision += 1; return refresh(); }));
      } else if (account) {
        // The account and its movements stay; it only stops being shown as a card.
        const before = app.debit[account.id] ?? null;
        await api.setDebitCard(account.id, "hidden");
        if (debt) await api.setCardTerms(account.id, null);
        remember(`«${name}» ya no es tarjeta; la cuenta y sus movimientos se conservan`, async () => {
          if (debt) await api.setCardTerms(account.id, debt.terms);
          await api.setDebitCard(account.id, before);
          await refresh();
        });
      }
      selected = ""; revision += 1;
      await refresh();
    } catch (e) { toast(String(e)); }
    finally { busy = false; }
  }
</script>

<Topbar title="Tarjetas" sub="Qué se cobra en cada una">
  {#snippet actions()}
    {#if app.settings?.debts_page}<button class="btn ghost" type="button" onclick={() => go("deudas")}><Icon name="alert" />Ver deudas</button>{/if}
    <button class="btn" type="button" disabled={!family.length} title={family.length ? undefined : "Primero agrega un familiar en Familia"} onclick={() => openFamilyCard(null)}><Icon name="plus" />De un familiar</button>
    <button class="btn primary" type="button" onclick={openCardAccount}><Icon name="plus" />Mi tarjeta</button>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}

{#if loading}
  <p class="muted">Cargando tarjetas…</p>
{:else if !card}
  <article class="card"><p class="muted">Aún no hay tarjetas. Agrega una tuya o la de un familiar para ver qué se cobra en ella.</p></article>
{:else}
  <div class="layout"><div class="part slim">
  {#if plastics.length}
    <ul class="deck" aria-label="Tarjetas">
      {#each plastics as item (item.key)}
        <li>
          <button class="plastic" type="button" style="--c:{item.color}" aria-pressed={item.key === card.key} onclick={() => selected = item.key}>
            <span class="top"><b>{item.name}</b>{#if item.account?.image}<AccountBadge account={item.account} size={28} />{/if}</span>
            <svg class="emv" viewBox="0 0 34 26" aria-hidden="true"><rect width="34" height="26" rx="4" /><path d="M0 9h11v8H0M34 9H23v8h11M11 0v26M23 0v26" /></svg>
            <span class="num digits">•••• {item.lastFour ?? "····"}</span>
            <span class="owner">{item.owner}</span>
          </button>
          {#if item.kind === "credit-pending"}
            <button class="link hint" type="button" onclick={() => toCredit(item)}><Icon name="plus" />Completar datos de crédito</button>
          {:else if !item.lastFour}
            <button class="link hint" type="button" onclick={() => item.debt ? openCard(item.debt) : item.familyCard ? openFamilyCard(item.familyCard) : openDigits(item)}><Icon name="plus" />Añadir últimos 4 dígitos</button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if wallets.length}
    <h2 class="group">Cartera</h2>
    <ul class="deck" aria-label="Cartera">
      {#each wallets as item (item.key)}
        <li>
          <button class="leather" type="button" style="--c:{item.color}" aria-pressed={item.key === card.key} onclick={() => selected = item.key}>
            <span class="top"><b>{item.name}</b><Icon name="wallet" /></span>
            <span class="num cash">{money(item.account!.balance)}</span>
            <span class="owner">En efectivo</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if hidden.length}
    <p class="muted hidden-list">No se muestran como tarjeta:
      {#each hidden as item (item.key)}<button class="link" type="button" onclick={() => mark(item.account!.id, null)}>Mostrar {item.name}</button>{/each}
    </p>
  {/if}

  </div><div class="part wide">
  <header class="detail-h">
    <h2>{cardLabel(card.name, card.lastFour)}</h2>
    {#if card.account}
      {@const account = card.account}
      {#if card.debt}<span class="muted">Debes <b class="num">{money(card.debt.debt)}</b></span>
      {:else}<span class="muted">Saldo <b class="num">{money(account.balance)}</b></span>{/if}
      <button class="btn sm ghost" type="button" onclick={() => go(`cuenta-${account.id}`)}><Icon name="list" />Movimientos</button>
      <button class="btn sm ghost" type="button" onclick={() => openAccountEdit(account.id)}><Icon name="gear" />Cuenta</button>
      {#if card.debt}
        <button class="btn sm" type="button" onclick={() => openCard(card.debt)}><Icon name="edit" />Editar</button>
      {:else if card.kind === "debit"}
        <button class="btn sm" type="button" onclick={() => openDigits(card)}><Icon name="edit" />{card.lastFour ? "Editar dígitos" : "Añadir dígitos"}</button>
        <button class="btn sm ghost" type="button" onclick={() => toCredit(card)}>Es de crédito</button>
      {:else if card.kind === "credit-pending"}
        <button class="btn sm primary" type="button" onclick={() => toCredit(card)}>Completar datos</button>
        <button class="btn sm ghost" type="button" onclick={() => openDigits(card)}>Es de débito</button>
      {/if}
    {:else}
      <span class="muted">{card.owner}</span>
      <button class="btn sm" type="button" onclick={() => openFamilyCard(card.familyCard)}><Icon name="edit" />Editar</button>
    {/if}
    {#if card.kind !== "wallet"}
      <button class="btn sm ghost" type="button" disabled={busy} onclick={remove}><Icon name="trash" />Eliminar</button>
    {/if}
  </header>

  {#snippet section(title: string, icon: string, rows: { id: number; name: string; meta: string; amount: number }[], empty: string)}
    <section class="card">
      <div class="card-h"><h2>{title}</h2><span class="chip">{rows.length}</span></div>
      {#if rows.length}
        <ul class="list rows">
          {#each rows as row (row.id)}
            <li class="row">
              <Merchant mark={markOf({ name: row.name, fallback: icon })} />
              <div class="grow"><p class="title">{row.name}</p><p class="meta">{row.meta}</p></div>
              <b class="num">{money(row.amount)}</b>
            </li>
          {/each}
        </ul>
      {:else}<p class="muted">{empty}</p>{/if}
    </section>
  {/snippet}

  {#if !off("suscripciones")}{@render section("Suscripciones", "repeat", subscriptions, "Ninguna suscripción se cobra aquí.")}{/if}
  {#if plans.length && !off("meses")}
    {@render section("Compras a meses", "cal", plans.map(p => ({ id: p.installment.id, name: p.installment.name, meta: `Faltan ${p.left} de ${p.installment.months}`, amount: p.monthly })), "")}
  {/if}
  {#if !off("cargos")}{@render section("Cargos", "card", charges, "Todavía no hay cargos aquí.")}{/if}
  </div></div>
{/if}

<dialog bind:this={dialog} aria-labelledby="card-form-title" onclose={closed}>
  <form novalidate onsubmit={save}>
    <div class="dlg-h"><div>
        <h2 id="card-form-title">{debitAccount ? debitAccount.name : editing ? "Editar tarjeta" : "Tarjeta de un familiar"}</h2>
        <p>{debitAccount ? "Tarjeta de débito. Solo los cuatro dígitos finales." : "Usa un nombre que reconozcas. No escribas el número completo."}</p></div>
      <button class="btn icon ghost" type="button" onclick={() => dialog?.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      {#if !debitAccount}
        {#if !editing}
          <label class="field">Familiar<select class="input" bind:value={memberId}>{#each family as f (f.member.id)}<option value={f.member.id}>{f.member.name}</option>{/each}</select></label>
        {/if}
        <label class="field">Alias de la tarjeta<input class="input" bind:value={alias} maxlength="80" placeholder="Ej. Tarjeta de mamá" /></label>
      {/if}
      <label class="field">Últimos 4 dígitos{debitAccount ? "" : " (opcional)"}<input class="input num" bind:value={lastFour} inputmode="numeric" autocomplete="off" placeholder="0042" /></label>
      {#if formError}<p class="err" role="alert">{formError}</p>{/if}
    </div>
    <div class="dlg-f"><button class="btn" type="button" onclick={() => dialog?.close()}>Cancelar</button><button class="btn primary" type="submit" disabled={busy}>Guardar</button></div>
  </form>
</dialog>

<style>
  .deck { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 14rem), 1fr)); gap: var(--space-3); }
  /* Real proportions (ISO 7810) and one flat color, like the plastic itself. */
  .plastic, .leather { position: relative; width: 100%; aspect-ratio: 1.586; display: flex; flex-direction: column; gap: var(--space-1); padding: var(--space-4); text-align: left; font: inherit; cursor: pointer;
    color: var(--plastic-ink); border: 0; border-radius: var(--r-panel); background: var(--c); }
  .emv { width: 34px; height: 26px; margin-top: var(--space-2); fill: var(--plastic-chip); }
  .emv path { fill: none; stroke: rgb(0 0 0 / .45); }
  .digits, .cash { margin-top: auto; }
  /* The strap that closes a wallet. */
  .leather::after { content: ""; position: absolute; right: 0; top: 50%; translate: 0 -50%; width: 30px; height: 30px; border-radius: var(--r-control) 0 0 var(--r-control); background: rgb(0 0 0 / .28); }
  .plastic[aria-pressed="true"], .leather[aria-pressed="true"] { box-shadow: 0 0 0 2px var(--canvas), 0 0 0 4px var(--ink); }
  .plastic:focus-visible, .leather:focus-visible { outline: 2px solid var(--brand); outline-offset: 2px; }
  /* Lista and Lado a lado: each card is one plain row with a small plastic in front, so many fit without scrolling. */
  :global(:is([data-view="lista"], [data-view="lado"])) .deck { grid-template-columns: minmax(0, 1fr); gap: var(--space-1); }
  :global(:is([data-view="lista"], [data-view="lado"])) :is(.plastic, .leather) { aspect-ratio: auto; display: grid; grid-template-columns: 54px minmax(0, 1fr) auto; column-gap: var(--space-3); row-gap: 0; align-items: center; padding: var(--space-2); border-radius: var(--r-control); background: none; color: var(--ink); }
  :global(:is([data-view="lista"], [data-view="lado"])) :is(.plastic, .leather)::before { content: ""; grid-row: 1 / 3; width: 54px; height: 34px; border-radius: 4px; background: var(--c); }
  :global(:is([data-view="lista"], [data-view="lado"])) .leather::after { content: none; }
  :global(:is([data-view="lista"], [data-view="lado"])) .emv { position: absolute; left: 14px; top: 50%; width: 11px; height: 8px; margin: -4px 0 0; }
  :global(:is([data-view="lista"], [data-view="lado"])) .top { grid-column: 2; grid-row: 1; }
  :global(:is([data-view="lista"], [data-view="lado"])) .top :global(:is(.badge, svg)) { display: none; }
  :global(:is([data-view="lista"], [data-view="lado"])) .top b { font-size: var(--text-md); }
  :global(:is([data-view="lista"], [data-view="lado"])) .owner { grid-column: 2; grid-row: 2; color: var(--muted); }
  :global(:is([data-view="lista"], [data-view="lado"])) :is(.digits, .cash) { grid-column: 3; grid-row: 1 / 3; margin: 0; font-size: var(--text-md); }
  :global(:is([data-view="lista"], [data-view="lado"])) :is(.plastic, .leather)[aria-pressed="true"] { background: var(--surface-2); box-shadow: inset 0 0 0 1px var(--ink); }
  .cash { font-size: var(--text-xl); }
  .hint { display: inline-flex; align-items: center; gap: 4px; margin-top: 6px; }
  .group { font-size: var(--text-md); color: var(--muted); margin: 0 4px -8px; }
  .hidden-list { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .top { display: flex; justify-content: space-between; gap: var(--space-2); overflow-wrap: anywhere; }
  .top b { font-size: var(--text-lg); font-weight: 600; }
  .digits { font-size: var(--text-lg); }
  .owner { color: var(--plastic-muted); font-size: var(--text-md); }
  .detail-h { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
  .detail-h h2 { margin-right: auto; overflow-wrap: anywhere; }
  .rows { padding: 0; list-style: none; }
  .rows .grow { overflow-wrap: anywhere; }
</style>
