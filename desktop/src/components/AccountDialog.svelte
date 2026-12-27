<script lang="ts">
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { accountDialog } from "../lib/dialogs.svelte";
  import { isoDay, money } from "../lib/format";
  import { parseCents } from "../lib/quick-parse";
  import { ACCOUNT_TYPES, accountType, type AccountType } from "../lib/accounts";
  import { parseLastFour } from "../lib/card-number";
  import { remember, toast } from "../lib/undo.svelte";
  import { cardForm, cardTerms } from "../lib/debts";
  import CardFields from "./CardFields.svelte";
  import StylePicker from "./StylePicker.svelte";
  import DatePicker from "./DatePicker.svelte";
  import Icon from "./Icon.svelte";

  let dialog: HTMLDialogElement;
  let name = $state(""), opening = $state(""), date = $state(""), offBudget = $state(false), closed = $state(false), error = $state(""), saving = $state(false);
  let kind = $state<AccountType>("debit"), card = $state(cardForm(null)), digits = $state("");
  let type = $derived(ACCOUNT_TYPES.find(t => t.id === kind)!);
  let icon = $state<string | null>(null), color = $state<string | null>(null);
  // Creating takes two steps: what it is, then its data.
  let choosing = $state(false);
  let editing = $derived(app.accounts.find(a => a.id === accountDialog.id) ?? null);

  $effect(() => { if (accountDialog.open) untrack(fill); });
  function fill() {
    const account = editing, debt = app.cards.find(c => c.accountId === accountDialog.id);
    opening = ""; error = ""; saving = false; date = isoDay(app.today);
    name = account?.name ?? ""; closed = account?.closed ?? false;
    icon = account?.icon ?? null; color = account?.color ?? null;
    card = cardForm(debt?.terms ?? null);
    const stored = account ? app.debit[account.id] : undefined;
    digits = stored && stored !== "hidden" ? stored : "";
    pick(account ? accountType(account, !!debt, stored) : accountDialog.type ?? "debit");
    if (account) offBudget = account.offBudget;
    choosing = !account && !accountDialog.type;
    if (!dialog.open) dialog.showModal();
  }

  function pick(next: AccountType) {
    kind = next;
    offBudget = ACCOUNT_TYPES.find(t => t.id === next)!.offBudget;
  }
  function choose(next: AccountType) { pick(next); choosing = false; }

  /** Everything the dialog can change on an existing account, as it was, for undo. */
  function snapshot(id: number) {
    const account = app.accounts.find(a => a.id === id)!, terms = app.cards.find(c => c.accountId === id)?.terms ?? null;
    const mark = app.debit[id] ?? null;
    const was = { name: account.name, offBudget: account.offBudget, closed: account.closed, kind: accountType(account, !!terms, mark ?? undefined) };
    return async () => {
      await api.editAccount(id, was);
      await api.setCardTerms(id, terms);
      await api.setDebitCard(id, mark);
      await api.setAccountStyle(id, account.icon, account.color);
      await refresh();
    };
  }

  async function submit(e: SubmitEvent) {
    if ((e.submitter as HTMLButtonElement | null)?.value !== "save") return;
    e.preventDefault();
    const cents = opening.trim() ? parseCents(opening) : 0;
    if (!name.trim()) { error = "Ponle un nombre, por ejemplo “Banco” o “Tarjeta”."; return; }
    if (cents === null) { error = "Escribe un saldo válido, por ejemplo 1,250.50 o -300 si es deuda."; return; }
    const terms = kind === "credit" ? cardTerms(card) : null;
    if (typeof terms === "string") { error = terms; return; }
    let lastFour: string | null = null;
    try { if (kind === "debit") lastFour = parseLastFour(digits); }
    catch (err) { error = err instanceof Error ? err.message : String(err); return; }
    saving = true;
    try {
      if (editing) await update(editing, terms, lastFour); else await create(cents, terms, lastFour);
    } catch (err) { error = String(err); } finally { saving = false; }
  }

  async function create(cents: number, terms: api.CardTerms | null, lastFour: string | null) {
    const id = await api.createAccount(name.trim(), offBudget, cents || null, date, terms);
    const style = type.icon ?? icon;
    if (style || color) await api.setAccountStyle(id, style, color);
    if (lastFour) await api.setDebitCard(id, lastFour);
    const { created } = accountDialog;
    dialog.close(); await refresh();
    if (created) created(id); else go(`cuenta-${id}`);
    toast(`Cuenta creada${cents ? ` con ${money(cents)}` : ""}`);
  }

  async function update(account: api.AccountOverview, terms: api.CardTerms | null, lastFour: string | null) {
    const undoEdit = snapshot(account.id);
    const before = accountType(account, app.cards.some(c => c.accountId === account.id), app.debit[account.id]);
    await api.editAccount(account.id, { name: name.trim(), offBudget, closed, kind: kind === before ? undefined : kind });
    if (kind === "credit") await api.setCardTerms(account.id, terms);
    if (kind === "debit") await api.setDebitCard(account.id, lastFour ?? (app.debit[account.id] === "hidden" ? "hidden" : null));
    await api.setAccountStyle(account.id, kind === "other" ? icon : kind === before ? account.icon : type.icon, color);
    remember("Cuenta actualizada", undoEdit);
    dialog.close(); await refresh();
  }

  async function remove() {
    const account = editing;
    if (!account) return;
    try {
      await api.deleteAccount(account.id);
      dialog.close();
      if (app.route === `cuenta-${account.id}`) go("movimientos");
      await refresh();
      toast(`Borraste la cuenta «${account.name}»`);
    } catch (err) { error = String(err); }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="account-title" onclose={() => { accountDialog.open = false; accountDialog.created = null; }}>
  <form method="dialog" novalidate onsubmit={submit}>
    <div class="dlg-h"><div><h2 id="account-title">{editing ? "Editar cuenta" : choosing ? "¿Qué quieres agregar?" : `Nueva cuenta · ${type.label}`}</h2>
        <p>{choosing ? "Cada tipo pide sus propios datos." : type.hint}</p></div>
      <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      {#if choosing || editing}
        <div class="types" role="group" aria-label="Tipo de cuenta">
          {#each ACCOUNT_TYPES as t (t.id)}
            <button class="type" type="button" aria-pressed={!choosing && kind === t.id} onclick={() => choose(t.id)}>
              <Icon name={t.icon ?? "star"} /><b>{t.label}</b><small>{t.hint}</small>
            </button>
          {/each}
        </div>
      {/if}
      {#if !choosing}
        <!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
        <label class="field">Nombre<input class="input" bind:value={name} placeholder={type.placeholder} autofocus /></label>
        {#if !editing}
          <div class="two">
            <label class="field"><span>Saldo actual <span class="opt">· opcional</span></span><input class="input num" bind:value={opening} inputmode="decimal" placeholder="0.00" aria-describedby="opening-hint" /><small id="opening-hint">{kind === "credit" || kind === "loan" ? "Lo que debes va en negativo, p. ej. -1500." : "Lo que tienes hoy."}</small></label>
            <div class="field">A la fecha<DatePicker bind:value={date} label="A la fecha" /></div>
          </div>
        {/if}
        {#if kind === "debit"}
          <label class="field"><span>Últimos 4 dígitos <span class="opt">· opcional</span></span><input class="input num" bind:value={digits} inputmode="numeric" autocomplete="off" placeholder="0042" /></label>
        {:else if kind === "credit"}<CardFields bind:form={card} />{/if}
        <StylePicker bind:icon bind:color icons={kind === "other"} />
        <label class="setting" style="padding-bottom:0"><div class="grow"><b>Fuera del presupuesto</b><p>Para inversiones o ahorros que no usas en el día a día.</p></div><input type="checkbox" role="switch" class="switch" bind:checked={offBudget} /></label>
        {#if editing}
          <label class="setting" style="padding-bottom:0"><div class="grow"><b>Cuenta cerrada</b><p>Se guarda su historial y deja de aparecer al registrar.</p></div><input type="checkbox" role="switch" class="switch" bind:checked={closed} /></label>
        {/if}
      {/if}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    <div class="dlg-f">
      {#if editing}<button class="btn ghost" type="button" style="margin-right:auto" onclick={remove}><Icon name="trash" />Borrar</button>
      {:else if !choosing}<button class="btn ghost" type="button" style="margin-right:auto" onclick={() => choosing = true}><Icon name="left" />Cambiar tipo</button>{/if}
      <button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button>
      {#if !choosing}<button class="btn primary" value="save" disabled={saving}>{editing ? "Guardar" : "Crear cuenta"}</button>{/if}
    </div>
  </form>
</dialog>

<style>
  .types { display: grid; grid-template-columns: repeat(auto-fill, minmax(7.5rem, 1fr)); gap: var(--space-2); margin: 0; padding: 0; border: 0; }
  .type { font: inherit; color: var(--ink); background: none; display: grid; justify-items: center; align-content: start; gap: 2px; padding: 10px 6px; text-align: center; border: 1px solid var(--border); border-radius: var(--r-panel); cursor: pointer; }
  .type small { color: var(--muted); font-size: var(--text-sm); }
  .type[aria-pressed="true"] { border-color: var(--ink); background: var(--surface-2); }
  .type:focus-visible { outline: 2px solid var(--brand); outline-offset: 2px; }
</style>
