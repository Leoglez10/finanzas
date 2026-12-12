<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../lib/api";
  import { familyPayment, familyPaymentKey } from "../lib/family";
  import { cardLabel } from "../lib/card-number";
  import { parseCents } from "../lib/quick-parse";
  import { money } from "../lib/format";

  let { subscription, memberId, accounts, cards, onClose, onSaved }: {
    subscription: api.FamilySubscription;
    memberId: number;
    accounts: api.AccountOverview[];
    cards: api.FamilyCard[];
    onClose: () => void;
    onSaved: (deleted: boolean) => void;
  } = $props();

  let dialog: HTMLDialogElement;
  let nameInput: HTMLInputElement;
  let name = $state("");
  let amount = $state("");
  let start = $state("");
  let frequency = $state<api.Frequency>("monthly");
  let paymentValue = $state("");
  let autoPost = $state(false);
  let busy = $state(false);
  let error = $state("");
  let confirmDelete = $state(false);
  const frequencyLabels: Record<api.Frequency, string> = { daily: "Diaria", weekly: "Semanal", monthly: "Mensual", yearly: "Anual" };

  onMount(() => {
    name = subscription.name;
    amount = (subscription.amount / 100).toFixed(2);
    start = subscription.start ?? subscription.nextDate ?? "";
    frequency = subscription.frequency ?? "monthly";
    paymentValue = familyPaymentKey(subscription);
    autoPost = subscription.active && subscription.autoPost;
    dialog.showModal();
    nameInput.focus();
  });

  function closed() { onClose(); }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy || confirmDelete) return;
    error = "";
    const cents = parseCents(amount);
    const payment = familyPayment(paymentValue);
    if (!name.trim()) { error = "Escribe el nombre de la suscripción."; return; }
    if (cents === null || cents <= 0) { error = "Escribe un importe mayor que cero."; return; }
    if (!start || !/^\d{4}-\d{2}-\d{2}$/.test(start)) { error = "Selecciona la fecha de inicio."; return; }
    if (!payment) { error = "Selecciona un método de pago."; return; }
    busy = true;
    try {
      await api.updateFamilySubscription(memberId, subscription.id, {
        name: name.trim(), amount: cents, payment, start, frequency,
        autoPost: subscription.active && autoPost,
      });
      onSaved(false);
      dialog.close();
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally { busy = false; }
  }

  async function remove() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await api.deleteFamilySubscription(memberId, subscription.id);
      onSaved(true);
      dialog.close();
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally { busy = false; }
  }
</script>

<dialog bind:this={dialog} class="subscription-dialog" aria-labelledby="subscription-dialog-title" onclose={closed} oncancel={event => { if (busy) event.preventDefault(); }}
  onclick={event => { if (!busy && event.target === dialog) dialog.close(); }}>
  <form class="dialog-content" onsubmit={save}>
    <div class="dialog-heading">
      <div><p class="eyebrow">Suscripción</p><h2 id="subscription-dialog-title">Editar {subscription.name}</h2></div>
      <button class="btn ghost close" type="button" aria-label="Cerrar" disabled={busy} onclick={() => dialog.close()}>×</button>
    </div>
    {#if !subscription.active}<p class="notice" role="status">Esta suscripción está detenida. Guardar cambios no la reactivará ni programará nuevos cobros.</p>{/if}

    <div class="fields">
      <div class="field"><label for="subscription-name">Nombre</label><input bind:this={nameInput} id="subscription-name" class="input" bind:value={name} disabled={busy} required /></div>
      <div class="field"><label for="subscription-amount">Importe</label><input id="subscription-amount" class="input" inputmode="decimal" bind:value={amount} disabled={busy} required /></div>
      <div class="field"><label for="subscription-start">Inicio del ciclo</label><input id="subscription-start" class="input" type="date" bind:value={start} disabled={busy} required /></div>
      <div class="field"><label for="subscription-frequency">Frecuencia</label><select id="subscription-frequency" class="input" bind:value={frequency} disabled={busy}>
        {#each Object.entries(frequencyLabels) as [value, label]}<option value={value}>{label}</option>{/each}
      </select></div>
      <div class="field"><label for="subscription-payment">Método de pago</label><select id="subscription-payment" class="input" bind:value={paymentValue} disabled={busy} required>
        <option value="">Selecciona un método</option>
        {#if accounts.length}<optgroup label="Cuentas personales">{#each accounts as account}<option value={`personal:${account.id}`}>{cardLabel(account.name, account.lastFour)}</option>{/each}</optgroup>{/if}
        {#if cards.length}<optgroup label="Tarjetas externas">{#each cards as card}<option value={`external:${card.id}`}>{cardLabel(card.alias, card.lastFour)}</option>{/each}</optgroup>{/if}
      </select></div>
    </div>
    <label class="auto"><input type="checkbox" bind:checked={autoPost} disabled={busy || !subscription.active} /> Registrar cobros automáticamente</label>
    <p class="muted current-payment">Método actual: {subscription.paymentLabel} · {money(subscription.amount)}</p>
    {#if error}<p class="error" role="alert">{error}</p>{/if}

    {#if confirmDelete}
      <p class="notice" role="status">Se eliminará la suscripción. Los cobros anteriores se conservarán.</p>
      <div class="actions"><button class="btn ghost" type="button" disabled={busy} onclick={() => confirmDelete = false}>Conservar</button><button class="btn danger" type="button" disabled={busy} onclick={remove}>Sí, eliminar</button></div>
    {:else}
      <div class="actions"><button class="btn danger ghost" type="button" disabled={busy} onclick={() => confirmDelete = true}>Eliminar suscripción</button><span class="spacer"></span><button class="btn ghost" type="button" disabled={busy} onclick={() => dialog.close()}>Cancelar</button><button class="btn primary" type="submit" disabled={busy}>Guardar cambios</button></div>
    {/if}
  </form>
</dialog>

<style>
  .subscription-dialog { width: min(38rem, calc(100vw - 2rem)); max-height: min(90vh, 48rem); padding: 0; border: 1px solid var(--border); border-radius: var(--r-panel); color: var(--ink); background: var(--surface); box-shadow: var(--shadow-float); }
  .subscription-dialog::backdrop { background: rgb(0 0 0 / .55); }
  .dialog-content { padding: var(--space-4); }
  .dialog-heading, .actions { display: flex; align-items: center; gap: var(--space-2); }
  .dialog-heading { justify-content: space-between; margin-bottom: var(--space-3); }
  h2 { margin: 0; overflow-wrap: anywhere; }
  .eyebrow { margin: 0 0 var(--space-1); color: var(--muted); font-size: .8rem; }
  .fields { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr)); gap: var(--space-3); }
  .field { display: grid; gap: var(--space-1); }
  .auto { display: flex; gap: var(--space-2); align-items: center; margin-top: var(--space-3); }
  .current-payment { margin: var(--space-2) 0; }
  .notice { padding: var(--space-2); border-radius: var(--r-control); background: var(--surface-2); }
  .error { color: var(--expense); }
  .btn.danger { color: var(--expense); }
  .actions { flex-wrap: wrap; justify-content: flex-end; margin-top: var(--space-3); }
  .spacer { flex: 1; }
  .close { font-size: 1.4rem; line-height: 1; }
  @media (max-width: 32rem) { .actions { flex-wrap: wrap; } .spacer { display: none; } }
</style>
