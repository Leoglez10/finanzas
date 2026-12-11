<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../lib/api";
  import { app, refresh } from "../lib/app.svelte";
  import { familyPayment, familyMonthTotal } from "../lib/family";
  import { money } from "../lib/format";
  import { parseCents } from "../lib/quick-parse";

  let members = $state<api.FamilyMember[]>([]);
  let details = $state<api.FamilyDetails | null>(null);
  const requestedMember = Number(new URLSearchParams(app.route.split("?")[1] ?? "").get("familiar"));
  let memberId = $state<number | undefined>(requestedMember > 0 ? requestedMember : undefined);
  let name = $state("");
  let alias = $state("");
  let concept = $state("");
  let method = $state("");
  let amount = $state("");
  let date = $state("");
  let today = $state("");
  let kind = $state<"expense" | "subscription">("expense");
  let frequency = $state<api.Frequency>("monthly");
  let autoPost = $state(false);
  let busy = $state(false);
  let loading = $state(true);
  let error = $state("");
  let notice = $state("");
  let revision = $state(0);
  const accounts = $derived(app.accounts.filter(account => !account.closed));
  const monthTotal = $derived(familyMonthTotal(details?.charges ?? [], today.slice(0, 7)));
  const frequencies: Record<api.Frequency, string> = { daily: "Diaria", weekly: "Semanal", monthly: "Mensual", yearly: "Anual" };
  const dateLabel = (value: string) => value.split("-").reverse().join("/");

  onMount(() => { void api.today().then(value => { today = date = value; }).catch(report); });
  const report = (err: unknown) => { error = String(err); };

  $effect(() => {
    void app.version; void revision;
    let active = true;
    api.familyMembers().then(rows => {
      if (!active) return;
      members = rows;
      if (!rows.some(row => row.id === memberId)) memberId = rows[0]?.id;
      loading = false;
    }).catch(err => { if (active) { report(err); loading = false; } });
    return () => { active = false; };
  });

  $effect(() => {
    const id = memberId; void app.version; void revision;
    if (id === undefined) return;
    let active = true;
    api.familyDetails(id).then(value => { if (active) details = value; })
      .catch(err => { if (active) report(err); });
    return () => { active = false; };
  });

  function selectMember(id: number) {
    if (id === memberId) return;
    details = null;
    method = "";
    concept = amount = alias = "";
    date = today;
    memberId = id;
  }

  async function run(work: () => Promise<void>) {
    if (busy) return;
    busy = true; error = ""; notice = "";
    try { await work(); revision += 1; }
    catch (err) { report(err); }
    finally { busy = false; }
  }

  function createMember(event: SubmitEvent) {
    event.preventDefault();
    void run(async () => {
      const member = await api.addFamilyMember(name);
      members = [...members, member];
      selectMember(member.id);
      name = "";
      notice = "Familiar agregado";
    });
  }

  function createCard(event: SubmitEvent) {
    event.preventDefault();
    const id = memberId;
    if (id === undefined) return;
    void run(async () => {
      const card = await api.addFamilyCard(id, alias);
      if (details) details.cards = [...details.cards, card];
      method = `external:${card.id}`;
      alias = "";
      notice = "Tarjeta externa agregada";
    });
  }

  function addItem(event: SubmitEvent) {
    event.preventDefault();
    const id = memberId;
    if (id === undefined) return;
    const payment = familyPayment(method);
    const draftName = concept;
    const draftDate = date;
    const draftKind = kind;
    void run(async () => {
      const cents = parseCents(amount);
      if (!cents || cents <= 0) throw new Error("Escribe un importe mayor que cero.");
      if (!payment) throw new Error("Selecciona un método de pago.");
      const draft = { name: draftName, amount: cents, payment };
      if (draftKind === "expense") await api.addFamilyCharge(id, { ...draft, date: draftDate });
      else await api.addFamilySubscription(id, { ...draft, start: draftDate, frequency, autoPost });
      concept = amount = "";
      notice = draftKind === "expense" ? "Gasto registrado" : "Suscripción guardada";
      await refresh();
    });
  }

  function stopSubscription(id: number) {
    const member = memberId;
    if (member === undefined) return;
    void run(async () => {
      await api.stopFamilySubscription(member, id);
      notice = "Suscripción detenida. Los cobros anteriores se conservan.";
      await refresh();
    });
  }

  function register(id: number) {
    const member = memberId;
    if (member === undefined) return;
    void run(async () => {
      await api.postFamilySubscription(member, id);
      notice = "Cobro registrado";
      await refresh();
    });
  }
</script>

<header class="family-heading">
  <h1>Familia</h1>
  <p class="muted">Lleva los gastos y las suscripciones de otras personas sin cambiar de perfil.</p>
</header>

<div class="family-grid">
  <section class="card family-people" aria-labelledby="family-people-title">
    <h2 id="family-people-title">Familiares</h2>
    {#if loading}
      <p class="muted">Cargando…</p>
    {:else if members.length === 0}
      <p class="muted">Agrega a la primera persona cuyos gastos quieres llevar.</p>
    {:else}
      <label for="family-person">Ver gastos de</label>
      <select id="family-person" value={memberId} disabled={busy} onchange={event => selectMember(Number(event.currentTarget.value))}>
        {#each members as member (member.id)}
          <option value={member.id}>{member.name}</option>
        {/each}
      </select>
    {/if}
    <form aria-labelledby="family-people-title" onsubmit={createMember}>
      <label for="family-name">Nombre del familiar</label>
      <input id="family-name" name="name" bind:value={name} maxlength="80" placeholder="Ej. Mamá" required />
      <button type="submit" disabled={busy}>Agregar familiar</button>
    </form>
  </section>

  {#if memberId !== undefined && details}
    <section class="card" aria-labelledby="family-add-title">
      <h2 id="family-add-title">Nuevo registro</h2>
      <form class="family-form" aria-labelledby="family-add-title" onsubmit={addItem}>
        <fieldset>
          <legend>Tipo de registro</legend>
          <label><input name="kind" type="radio" bind:group={kind} value="expense" disabled={busy} /> Gasto</label>
          <label><input name="kind" type="radio" bind:group={kind} value="subscription" disabled={busy} /> Suscripción</label>
        </fieldset>
        <div class="fields">
          <label for="family-concept">Concepto<input id="family-concept" name="concept" bind:value={concept} required /></label>
          <label for="family-amount">Importe<input id="family-amount" name="amount" inputmode="decimal" bind:value={amount} required /></label>
          <label for="family-date">{kind === "subscription" ? "Primer cobro" : "Fecha del gasto"}<input id="family-date" name="date" type="date" bind:value={date} required /></label>
          <label for="family-method">Método de pago
            <select id="family-method" name="payment" bind:value={method} required>
              <option value="" disabled>Seleccionar</option>
              {#if accounts.length}
                <optgroup label="Mis cuentas y tarjetas">
                  {#each accounts as account (account.id)}<option value={`personal:${account.id}`}>{account.name}</option>{/each}
                </optgroup>
              {/if}
              {#if details.cards.length}
                <optgroup label="Tarjetas del familiar">
                  {#each details.cards as card (card.id)}<option value={`external:${card.id}`}>{card.alias}</option>{/each}
                </optgroup>
              {/if}
            </select>
          </label>
        </div>
        {#if kind === "subscription"}
          <label for="family-frequency">Frecuencia
            <select id="family-frequency" name="frequency" bind:value={frequency}>
              {#each Object.entries(frequencies) as [value, label]}<option {value}>{label}</option>{/each}
            </select>
          </label>
          <label><input name="autoPost" type="checkbox" bind:checked={autoPost} /> Registrar en la app automáticamente</label>
          <p class="muted">La app registra el gasto; no realiza el cobro.</p>
        {/if}
        {#if !accounts.length && !details.cards.length}<p class="muted">Agrega una tarjeta externa o crea una cuenta para elegir el método de pago.</p>{/if}
        <button class="primary" type="submit" disabled={busy || (!accounts.length && !details.cards.length)}>{kind === "expense" ? "Registrar gasto" : "Guardar suscripción"}</button>
      </form>
      <details>
        <summary id="family-card-title">Agregar tarjeta externa</summary>
        <form aria-labelledby="family-card-title" onsubmit={createCard}>
          <label for="family-card">Alias de la tarjeta</label>
          <p id="family-card-hint" class="muted">Usa un nombre que reconozcas, no el número de la tarjeta.</p>
          <input id="family-card" name="alias" aria-describedby="family-card-hint" bind:value={alias} maxlength="80" required />
          <button type="submit" disabled={busy}>Guardar tarjeta externa</button>
        </form>
      </details>
    </section>

    <section class="card" aria-labelledby="family-subscriptions-title">
      <h2 id="family-subscriptions-title">Suscripciones</h2>
      {#if details.subscriptions.length === 0}
        <p class="muted">Todavía no hay suscripciones.</p>
      {:else}
        <ul class="items">
          {#each details.subscriptions as subscription (subscription.id)}
            <li>
              <div>
                <strong>{subscription.name}</strong> · {money(subscription.amount)}
                <p class="muted">
                  {subscription.paymentLabel}{subscription.frequency ? ` · ${frequencies[subscription.frequency]}` : ""}
                  · {subscription.nextDate ? `Próximo cobro: ${dateLabel(subscription.nextDate)}` : "Sin próximo cobro"}
                  {subscription.autoPost && subscription.nextDate ? " · Registro automático" : ""}
                </p>
              </div>
              {#if subscription.nextDate}
                <div class="row-actions">
                  <button type="button" disabled={busy} onclick={() => register(subscription.id)} aria-label={`Registrar cobro de ${subscription.name}`}>Registrar cobro</button>
                  <button type="button" disabled={busy} onclick={() => stopSubscription(subscription.id)} aria-label={`Detener suscripción de ${subscription.name}`}>Detener</button>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="card" aria-labelledby="family-expenses-title">
      <h2 id="family-expenses-title">Gastos</h2>
      {#if today}<p>Este mes: <strong>{money(monthTotal)}</strong></p>{/if}
      {#if details.charges.length === 0}
        <p class="muted">Todavía no hay gastos registrados.</p>
      {:else}
        <ul class="items">
          {#each details.charges as charge (charge.id)}
            <li><div><strong>{charge.name}</strong><p class="muted">{dateLabel(charge.date)} · {charge.paymentLabel}{charge.entryId === null ? " · Externo" : ""}</p></div><span>{money(charge.amount)}</span></li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
</div>
<div class="family-status" aria-live="polite">{error || notice}</div>

<style>
  .family-heading { margin-bottom: 1.25rem; }
  .family-heading p, .card p { margin: .35rem 0; }
  .family-grid, .fields { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr)); gap: 1rem; }
  .family-grid { align-items: start; }
  .card { padding: 1rem; min-width: 0; }
  form, .fields label { display: grid; gap: .45rem; }
  form { margin-top: .65rem; }
  button { width: fit-content; }
  .family-people select, .fields input, .fields select { width: 100%; }
  fieldset { padding: .35rem .6rem; min-width: 0; }
  fieldset label { display: inline-block; margin-inline-end: .75rem; }
  details { margin-top: 1rem; }
  summary { cursor: pointer; }
  .items { display: grid; gap: .85rem; padding: 0; list-style: none; margin: .85rem 0 0; }
  .items li { display: flex; justify-content: space-between; gap: .6rem; align-items: start; }
  .items li div { min-width: 0; overflow-wrap: anywhere; }
  .row-actions { display: flex; flex-wrap: wrap; justify-content: end; gap: .35rem; }
  .family-status { min-height: 1.5em; margin-top: .6rem; }
</style>
