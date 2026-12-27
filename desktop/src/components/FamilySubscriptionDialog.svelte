<script lang="ts">
  import { onMount, untrack } from "svelte";
  import * as api from "../lib/api";
  import { emptySplit, familyPayment, familyPaymentKey, parseSplit, splitForm } from "../lib/family";
  import { cardLabel } from "../lib/card-number";
  import { parseCents } from "../lib/quick-parse";
  import FamilySplit from "./FamilySplit.svelte";
  import Icon from "./Icon.svelte";

  let { subscription, memberId, accounts, cards, removing = false, onClose, onSaved }: {
    /** Opens it already asking to confirm the deletion. */
    removing?: boolean;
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
  let split = $state(emptySplit());
  let external = $derived(paymentValue.startsWith("external:"));
  let busy = $state(false);
  let error = $state("");
  let confirmDelete = $state(untrack(() => removing));
  const frequencyLabels: Record<api.Frequency, string> = { daily: "Diaria", weekly: "Semanal", monthly: "Mensual", yearly: "Anual" };

  onMount(() => {
    name = subscription.name;
    amount = (subscription.amount / 100).toFixed(2);
    start = subscription.start ?? subscription.nextDate ?? "";
    frequency = subscription.frequency ?? "monthly";
    paymentValue = familyPaymentKey(subscription);
    autoPost = subscription.active && subscription.autoPost;
    split = splitForm(subscription);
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
        ...(external ? { split: parseSplit(split, memberId, cents) } : {}),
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

<dialog bind:this={dialog} aria-labelledby="subscription-dialog-title" onclose={closed} oncancel={event => { if (busy) event.preventDefault(); }}
  onclick={event => { if (!busy && event.target === dialog) dialog.close(); }}>
  <form onsubmit={save}>
    <div class="dlg-h"><div><h2 id="subscription-dialog-title">Editar {subscription.name}</h2><p>Suscripción</p></div>
      <button class="btn icon ghost" type="button" aria-label="Cerrar" disabled={busy} onclick={() => dialog.close()}><Icon name="x" /></button></div>
    <div class="dlg-b">
      {#if !subscription.active}<p class="notice" role="status">Esta suscripción está detenida. Guardar cambios no la reactivará ni programará nuevos cobros.</p>{/if}
      <label class="field">Nombre<input bind:this={nameInput} class="input" bind:value={name} disabled={busy} required /></label>
      <div class="pair">
        <label class="field">Importe<input class="input" inputmode="decimal" bind:value={amount} disabled={busy} required /></label>
        <label class="field">Frecuencia<select class="input" bind:value={frequency} disabled={busy}>
          {#each Object.entries(frequencyLabels) as [value, label]}<option value={value}>{label}</option>{/each}
        </select></label>
        <label class="field">Inicio del ciclo<input class="input" type="date" bind:value={start} disabled={busy} required /></label>
        <label class="field">Método de pago<select class="input" bind:value={paymentValue} disabled={busy} required>
          <option value="">Selecciona un método</option>
          {#if accounts.length}<optgroup label="Cuentas personales">{#each accounts as account}<option value={`personal:${account.id}`}>{cardLabel(account.name, account.lastFour)}</option>{/each}</optgroup>{/if}
          {#if cards.length}<optgroup label="Tarjetas y efectivo del familiar">{#each cards as card}<option value={`external:${card.id}`}>{cardLabel(card.alias, card.lastFour)}</option>{/each}</optgroup>{/if}
        </select></label>
      </div>
      {#if external}<FamilySplit bind:form={split} payerId={memberId} {amount} disabled={busy} />{/if}
      <label class="auto"><input type="checkbox" bind:checked={autoPost} disabled={busy || !subscription.active} /> Registrar cobros automáticamente</label>
      {#if confirmDelete}<p class="notice" role="status">Se eliminará la suscripción. Los cobros anteriores se conservarán.</p>{/if}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    <div class="dlg-f">
      {#if confirmDelete}
        <button class="btn ghost" type="button" disabled={busy} onclick={() => confirmDelete = false}>Conservar</button>
        <button class="btn danger" type="button" disabled={busy} onclick={remove}>Sí, eliminar</button>
      {:else}
        <button class="btn danger ghost delete" type="button" disabled={busy} onclick={() => confirmDelete = true}>Eliminar suscripción</button>
        <button class="btn" type="button" disabled={busy} onclick={() => dialog.close()}>Cancelar</button>
        <button class="btn primary" type="submit" disabled={busy}>Guardar cambios</button>
      {/if}
    </div>
  </form>
</dialog>

<style>
  h2 { overflow-wrap: anywhere; }
  .pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr)); gap: var(--space-4); }
  .auto { display: flex; gap: var(--space-2); align-items: center; font-size: var(--text-md); }
  .notice { padding: var(--space-2) var(--space-3); border-radius: var(--r-control); background: var(--surface-2); font-size: var(--text-md); }
  .btn.danger { color: var(--expense); }
  .delete { margin-right: auto; }
</style>
