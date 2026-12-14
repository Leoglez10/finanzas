<script lang="ts">
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { accountDialog } from "../lib/dialogs.svelte";
  import { isoDay, money } from "../lib/format";
  import { parseCents } from "../lib/quick-parse";
  import { ACCOUNT_TYPES, type AccountType } from "../lib/accounts";
  import { parseLastFour } from "../lib/card-number";
  import { toast } from "../lib/undo.svelte";
  import { cardForm, cardTerms } from "../lib/debts";
  import CardFields from "./CardFields.svelte";
  import StylePicker from "./StylePicker.svelte";
  import DatePicker from "./DatePicker.svelte";
  import Icon from "./Icon.svelte";

  let dialog: HTMLDialogElement;
  let name = $state(""), opening = $state(""), date = $state(""), offBudget = $state(false), error = $state(""), saving = $state(false);
  let kind = $state<AccountType>("debit"), card = $state(cardForm(null)), digits = $state("");
  let type = $derived(ACCOUNT_TYPES.find(t => t.id === kind)!);
  let icon = $state<string | null>(null), color = $state<string | null>(null);
  $effect(() => { if (accountDialog.open) untrack(() => { name = ""; opening = ""; pick(accountDialog.card ? "credit" : "debit"); card = cardForm(null); digits = ""; icon = null; color = null; error = ""; date = isoDay(app.today); if (!dialog.open) dialog.showModal(); }); });

  function pick(next: AccountType) {
    kind = next;
    offBudget = ACCOUNT_TYPES.find(t => t.id === next)!.offBudget;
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
      const id = await api.createAccount(name.trim(), offBudget, cents || null, date, terms);
      const style = type.icon ?? icon;
      if (style || color) await api.setAccountStyle(id, style, color);
      if (lastFour) await api.setDebitCard(id, lastFour);
      dialog.close(); await refresh(); go(`cuenta-${id}`);
      toast(`Cuenta creada${cents ? ` con ${money(cents)}` : ""}`);
    } catch (err) { error = String(err); } finally { saving = false; }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="account-title" onclose={() => accountDialog.open = false}>
  <form method="dialog" novalidate onsubmit={submit}>
    <div class="dlg-h"><div><h2 id="account-title">Nueva cuenta</h2><p>Elige qué es y ponle un nombre.</p></div>
      <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      <fieldset class="types">
        <legend class="sr">Tipo de cuenta</legend>
        {#each ACCOUNT_TYPES as t (t.id)}
          <label class="type">
            <input class="sr" type="radio" name="account-type" value={t.id} checked={kind === t.id} onchange={() => pick(t.id)} />
            <Icon name={t.icon ?? "star"} /><b>{t.label}</b><small>{t.hint}</small>
          </label>
        {/each}
      </fieldset>
      <!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
      <label class="field">Nombre<input class="input" bind:value={name} placeholder={type.placeholder} autofocus /></label>
      <div class="two">
        <label class="field"><span>Saldo actual <span class="opt">· opcional</span></span><input class="input num" bind:value={opening} inputmode="decimal" placeholder="0.00" aria-describedby="opening-hint" /><small id="opening-hint">{kind === "credit" || kind === "loan" ? "Lo que debes va en negativo, p. ej. -1500." : "Lo que tienes hoy."}</small></label>
        <div class="field">A la fecha<DatePicker bind:value={date} label="A la fecha" /></div>
      </div>
      {#if kind === "debit"}
        <label class="field"><span>Últimos 4 dígitos <span class="opt">· opcional</span></span><input class="input num" bind:value={digits} inputmode="numeric" autocomplete="off" placeholder="0042" /></label>
      {:else if kind === "credit"}<CardFields bind:form={card} />{/if}
      <StylePicker bind:icon bind:color icons={kind === "other"} />
      <label class="setting" style="padding-bottom:0"><div class="grow"><b>Fuera del presupuesto</b><p>Para inversiones o ahorros que no usas en el día a día.</p></div><input type="checkbox" role="switch" class="switch" bind:checked={offBudget} /></label>
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    <div class="dlg-f"><button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button><button class="btn primary" value="save" disabled={saving}>Crear cuenta</button></div>
  </form>
</dialog>

<style>
  .types { display: grid; grid-template-columns: repeat(auto-fill, minmax(7.5rem, 1fr)); gap: var(--space-2); margin: 0; padding: 0; border: 0; }
  .type { display: grid; justify-items: center; align-content: start; gap: 2px; padding: 10px 6px; text-align: center; border: 1px solid var(--border); border-radius: var(--r-panel); cursor: pointer; }
  .type small { color: var(--muted); font-size: var(--text-sm); }
  .type:has(:checked) { border-color: var(--brand); background: var(--brand-soft); color: var(--brand); }
  .type:has(:focus-visible) { outline: 2px solid var(--brand); outline-offset: 2px; }
</style>
