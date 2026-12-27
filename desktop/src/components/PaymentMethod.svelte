<script lang="ts">
  // What pays for something: one of my accounts or a relative's card. A missing card is added right here, with its data.
  import * as api from "../lib/api";
  import { accountKind } from "../lib/cards";
  import { app } from "../lib/app.svelte";
  import { cardLabel, parseLastFour } from "../lib/card-number";
  import { openAccountEdit, openCard, openNewCard } from "../lib/dialogs.svelte";
  import { duplicateCard, validateFamilyAlias } from "../lib/family";
  import Icon from "./Icon.svelte";

  let { value = $bindable(), accounts, cards = [], memberId, label = "Método de pago", empty = "Selecciona un método", id, disabled = false, oncard }: {
    /** `personal:ID`, `external:ID` or "" for none. */
    value: string;
    accounts: api.AccountOverview[];
    cards?: api.FamilyCard[];
    /** Whose cards can be added; without it only mine. */
    memberId?: number;
    label?: string; empty?: string; id?: string; disabled?: boolean;
    /** A relative's card was added or changed. */
    oncard?: () => void;
  } = $props();

  // Saved here and maybe not yet in `cards`, which the page reloads on its own.
  let saved = $state<api.FamilyCard[]>([]);
  let theirs = $derived([...cards.filter(c => !saved.some(s => s.id === c.id)), ...saved.filter(s => s.memberId === memberId)]);
  let account = $derived(accounts.find(a => value === `personal:${a.id}`));
  let debt = $derived(app.cards.find(c => c.accountId === account?.id && c.isCard) ?? null);
  let card = $derived(theirs.find(c => value === `external:${c.id}`));
  let hasData = $derived(account ? ["credit", "credit-pending", "debit"].includes(accountKind(account, !!debt, app.debit[account.id])) : !!card && !card.cash);

  // The relative's card being written: null when closed, `id` 0 for a new one.
  let form = $state<{ id: number; alias: string; lastFour: string } | null>(null);
  let error = $state(""), busy = $state(false);

  function choose(e: Event & { currentTarget: HTMLSelectElement }) {
    const next = e.currentTarget.value;
    if (!next.startsWith("new:")) { value = next; form = null; return; }
    e.currentTarget.value = value;
    if (next === "new:mine") openNewCard(id => { value = `personal:${id}`; });
    else { form = { id: 0, alias: "", lastFour: "" }; error = ""; }
  }
  function edit() {
    if (card) { form = { id: card.id, alias: card.alias, lastFour: card.lastFour ?? "" }; error = ""; }
    else if (debt) openCard(debt);
    else if (account && accountKind(account, false, app.debit[account.id]) === "credit-pending") openCard(null, account.id);
    else if (account) openAccountEdit(account.id);
  }
  async function save() {
    if (!form || busy || memberId === undefined) return;
    busy = true; error = "";
    try {
      const alias = validateFamilyAlias(form.alias, theirs, form.id || undefined), digits = parseLastFour(form.lastFour.trim());
      const done = form.id ? await api.updateFamilyCard(memberId, form.id, alias, digits) : await api.addFamilyCard(memberId, alias, digits);
      saved = [...saved.filter(c => c.id !== done.id), done];
      value = `external:${done.id}`; form = null;
      oncard?.();
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause);
      error = message.includes("UNIQUE constraint failed") ? duplicateCard : message;
    } finally { busy = false; }
  }
  // It lives inside another form: Enter saves the card, not the whole form.
  function keys(e: KeyboardEvent) {
    if (e.key === "Enter") { e.preventDefault(); void save(); }
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); form = null; }
  }
</script>

<div class="method">
  <label class="field" for={id}>{label}<select class="input" {id} {value} onchange={choose} {disabled}>
    <option value="">{empty}</option>
    {#if accounts.length}<optgroup label="Mis cuentas y tarjetas">{#each accounts as a (a.id)}<option value="personal:{a.id}">{cardLabel(a.name, a.lastFour)}</option>{/each}</optgroup>{/if}
    {#if theirs.length}<optgroup label="Tarjetas y efectivo del familiar">{#each theirs as c (c.id)}<option value="external:{c.id}">{cardLabel(c.alias, c.lastFour)}</option>{/each}</optgroup>{/if}
    <optgroup label="Agregar"><option value="new:mine">Tarjeta mía…</option>{#if memberId !== undefined}<option value="new:family">Tarjeta del familiar…</option>{/if}</optgroup>
  </select></label>
  {#if form}
    <div class="new" role="group" aria-label={form.id ? "Editar tarjeta del familiar" : "Nueva tarjeta del familiar"}>
      <!-- svelte-ignore a11y_autofocus (it was just asked for) -->
      <label class="field">Nombre de la tarjeta<input class="input" bind:value={form.alias} onkeydown={keys} maxlength="80" placeholder="Ej. Santander de mamá" autofocus /></label>
      <label class="field"><span>Últimos 4 dígitos <span class="opt">· opcional</span></span><input class="input num" bind:value={form.lastFour} onkeydown={keys} inputmode="numeric" autocomplete="off" placeholder="0042" /></label>
      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <div class="acts"><button class="btn sm ghost" type="button" onclick={() => form = null}>Cancelar</button><button class="btn sm" type="button" disabled={busy} onclick={save}>Guardar tarjeta</button></div>
    </div>
  {:else if hasData && !disabled}
    <button class="link" type="button" onclick={edit}><Icon name="edit" />Datos de la tarjeta</button>
  {/if}
</div>

<style>
  .method, .new { display: grid; gap: var(--space-2); align-content: start; }
  .new { padding: var(--space-3); border: 1px solid var(--border); border-radius: var(--r-control); }
  .acts { display: flex; justify-content: flex-end; gap: var(--space-2); }
  .link { justify-self: start; display: inline-flex; align-items: center; gap: 4px; }
</style>
