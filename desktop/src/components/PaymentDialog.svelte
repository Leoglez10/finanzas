<script lang="ts">
  import * as api from "../lib/api";
  import { app, go } from "../lib/app.svelte";
  import { cardLabel } from "../lib/card-number";
  import { dayMonth, dayNumber, daysBetween, isoDay, money, parseDay } from "../lib/format";
  import { asksSource, paidWith, paymentKey } from "../lib/payments";
  import { pay, paymentDialog, snooze } from "../lib/payments.svelte";
  import { helpText } from "../lib/help";
  import DatePicker from "./DatePicker.svelte";
  import Icon from "./Icon.svelte";

  let dialog: HTMLDialogElement;
  let amount = $state(""), date = $state(""), source = $state("");
  let family = $state<{ member: string; cards: api.FamilyCard[] }[]>([]);
  let error = $state(""), busy = $state(false);
  let editing = $derived(paymentDialog.editing);
  const income = (u: api.UpcomingItem) => u.amount > 0;

  $effect(() => { if (paymentDialog.open && !dialog.open) { error = ""; busy = false; dialog.showModal(); } });
  $effect(() => {
    const u = paymentDialog.editing;
    if (!u) return;
    amount = (Math.abs(u.amount) / 100).toFixed(2); date = isoDay(app.today);
    source = asksSource(u) ? "" : `personal:${u.accountId}`; error = "";
    // Money from someone else only makes sense for an expense that is yours.
    family = [];
    if (!income(u) && u.familyMemberId === undefined) void loadFamily();
  });
  async function loadFamily() {
    try {
      const members = await api.familyMembers();
      family = (await Promise.all(members.map(async m => ({ member: m.name, cards: (await api.familyDetails(m.id)).cards })))).filter(f => f.cards.length);
    } catch (e) { error = String(e); }
  }

  const when = (u: api.UpcomingItem) => {
    const d = parseDay(u.date), n = daysBetween(app.today, d);
    return n === 0 ? "vence hoy" : `${n < 0 ? "venció" : "vence"} el ${dayNumber(d)} ${dayMonth(d)}`;
  };
  function done(u: api.UpcomingItem) {
    paymentDialog.items = paymentDialog.items.filter(i => paymentKey(i) !== paymentKey(u));
    paymentDialog.editing = null;
    if (!paymentDialog.items.length) dialog.close();
  }
  async function record(u: api.UpcomingItem, paid?: api.Paid) {
    if (busy) return;
    busy = true; error = "";
    try { await pay(u, paid); done(u); } catch (e) { error = String(e); } finally { busy = false; }
  }
  /** One tap when the account is known and it is mine to pay; otherwise it asks where the money came from. */
  const yes = (u: api.UpcomingItem) => asksSource(u) ? void (paymentDialog.editing = u) : void record(u);
  const notYet = (u: api.UpcomingItem) => { snooze(u); done(u); };
  function save(e: SubmitEvent) {
    e.preventDefault();
    if (!editing) return;
    try { void record(editing, paidWith(editing, { amount, date, source })); } catch (cause) { error = (cause as Error).message; }
  }
  function closed() { paymentDialog.items.forEach(snooze); Object.assign(paymentDialog, { open: false, items: [], editing: null }); }
</script>

<dialog bind:this={dialog} aria-labelledby="payment-title" onclose={closed}>
  <form novalidate onsubmit={save}>
    <div class="dlg-h"><div>
        <h2 id="payment-title">{editing ? editing.name : paymentDialog.items.some(u => !income(u)) ? "¿Ya hiciste estos pagos?" : "¿Ya recibiste esto?"}</h2>
        <p>{editing ? "Cuéntame cómo fue y lo registro." : "Si dices que todavía no, te pregunto más tarde."}</p></div>
      <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      {#if editing}
        <div class="two">
          <!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
          <label class="field">{income(editing) ? "¿Cuánto recibiste?" : "¿Cuánto pagaste?"}<input class="input num" bind:value={amount} inputmode="decimal" autofocus /></label>
          <div class="field">¿Cuándo?<DatePicker bind:value={date} label="Fecha del pago" /></div>
        </div>
        <label class="field">{income(editing) ? "¿A dónde llegó?" : "¿De dónde salió el dinero?"}
          <select class="input" bind:value={source}>
            <option value="">Elige una opción</option>
            <optgroup label="Mis cuentas">{#each app.accounts.filter(a => !a.closed) as a (a.id)}<option value="personal:{a.id}">{cardLabel(a.name, a.lastFour)}</option>{/each}</optgroup>
            {#each family as f (f.member)}<optgroup label="Me lo dio {f.member}">{#each f.cards as c (c.id)}<option value="external:{c.id}">{cardLabel(c.alias, c.lastFour)}</option>{/each}</optgroup>{/each}
          </select></label>
        {#if source.startsWith("external:")}<p class="muted">Cuenta como gasto tuyo, cubierto por esa persona. Tus saldos no cambian.</p>
        {:else if !income(editing) && editing.familyMemberId === undefined}<p class="muted">¿Te lo dio alguien que no aparece? <button class="link" type="button" onclick={() => { dialog.close(); go("familia"); }}>Agrégalo en Familia</button></p>{/if}
      {:else}
        <div class="list">
          {#each paymentDialog.items as u (paymentKey(u))}
            <div class="row ask" role="group" aria-label={u.name}>
              <div class="grow"><p class="title">{u.name}</p>
                <p class="meta">{when(u)}{#if u.help}{" · "}{helpText(u.help, -u.mine)}{/if}{#if u.account}{" · "}{u.account}{/if}{#if u.accountId !== null}{" · "}<button class="text-link" type="button" disabled={busy} onclick={() => paymentDialog.editing = u}>Fue distinto</button>{/if}</p></div>
              <b class="num">{money(Math.abs(u.amount))}</b>
              <div class="answers">
                <button class="btn sm primary" type="button" disabled={busy} onclick={() => yes(u)}><Icon name="check" />{income(u) ? "Sí, ya llegó" : "Sí, ya pagué"}</button>
                <button class="btn sm" type="button" disabled={busy} onclick={() => notYet(u)}>Todavía no</button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    {#if editing}
      <div class="dlg-f">
        <button class="btn" type="button" disabled={busy} onclick={() => dialog.close()}>Cancelar</button>
        <button class="btn primary" disabled={busy}>Registrar</button></div>
    {/if}
  </form>
</dialog>

<style>
  .ask { flex-wrap: wrap; }
  .answers { display: flex; gap: var(--space-2); width: 100%; }
</style>
