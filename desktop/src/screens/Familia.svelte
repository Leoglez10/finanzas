<script lang="ts">
  import { onMount, tick } from "svelte";
  import Topbar from "../components/Topbar.svelte";
  import Kpi from "../components/Kpi.svelte";
  import Icon from "../components/Icon.svelte";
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
  type Editor = "expense" | "subscription" | "member" | "card";
  let editor = $state<Editor | null>(null);
  let editorInput = $state<HTMLInputElement>();
  let editorTrigger: HTMLButtonElement | undefined;
  async function openEditor(next: Editor, trigger: HTMLButtonElement) {
    editorTrigger = trigger;
    editor = next;
    error = "";
    await tick();
    editorInput?.focus();
  }
  async function closeEditor() {
    editor = null;
    await tick();
    if (editorTrigger?.isConnected) editorTrigger.focus();
    else document.getElementById("family-person")?.focus();
  }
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
      await closeEditor();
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
      await closeEditor();
    });
  }

  function addItem(event: SubmitEvent) {
    event.preventDefault();
    const id = memberId;
    if (id === undefined) return;
    const payment = familyPayment(method);
    const draftName = concept;
    const draftDate = date;
    const draftKind = editor;
    void run(async () => {
      const cents = parseCents(amount);
      if (!cents || cents <= 0) throw new Error("Escribe un importe mayor que cero.");
      if (!payment) throw new Error("Selecciona un método de pago.");
      const draft = { name: draftName, amount: cents, payment };
      if (draftKind === "expense") await api.addFamilyCharge(id, { ...draft, date: draftDate });
      else await api.addFamilySubscription(id, { ...draft, start: draftDate, frequency, autoPost });
      concept = amount = "";
      notice = draftKind === "expense" ? "Gasto registrado" : "Suscripción guardada";
      await closeEditor();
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

<div class="family-topbar">
  <Topbar title="Familia" sub="Gastos y suscripciones">
    {#snippet actions()}
      {#if details}
        <button class="btn" type="button" disabled={busy} aria-expanded={editor === "subscription"}
          onclick={e => openEditor("subscription", e.currentTarget)}><Icon name="repeat" /> Suscripción</button>
        <button class="btn primary" type="button" disabled={busy} aria-expanded={editor === "expense"}
          onclick={e => openEditor("expense", e.currentTarget)}><Icon name="plus" /> Gasto</button>
      {:else if !loading && members.length === 0}
        <button class="btn primary" type="button" disabled={busy} aria-expanded={editor === "member"}
          onclick={e => openEditor("member", e.currentTarget)}><Icon name="plus" /> Agregar familiar</button>
      {/if}
    {/snippet}
  </Topbar>
</div>

{#if editor === null && error}<p class="err" role="alert">{error}</p>{/if}
<p class="muted status" aria-live="polite">{notice}</p>

{#if members.length}
  <section class="card family-context" aria-label="Familiares">
    <div class="field">
      <label for="family-person">Familiar</label>
      <select class="input" id="family-person" value={memberId} disabled={busy}
        onchange={event => { editor = null; selectMember(Number(event.currentTarget.value)); }}>
        {#each members as member (member.id)}<option value={member.id}>{member.name}</option>{/each}
      </select>
    </div>
    <div class="family-actions">
      <button class="btn" type="button" disabled={busy} aria-expanded={editor === "member"}
        onclick={e => openEditor("member", e.currentTarget)}><Icon name="plus" /> Familiar</button>
      {#if details}
        <button class="btn" type="button" disabled={busy} aria-expanded={editor === "card"}
          onclick={e => openEditor("card", e.currentTarget)}><Icon name="card" /> Tarjeta externa</button>
      {/if}
    </div>
  </section>
{:else if !loading && editor === null}
  <section class="card" aria-labelledby="family-empty-title">
    <div class="card-h"><h2 id="family-empty-title">Aún no hay familiares</h2></div>
    <p class="muted">Agrega un familiar para registrar sus gastos y suscripciones por separado.</p>
  </section>
{/if}

{#if editor !== null}
  <section class="card editor" aria-labelledby="family-editor-title">
    <div class="card-h">
      <h2 id="family-editor-title">{editor === "expense" ? "Registrar gasto" : editor === "subscription" ? "Nueva suscripción" : editor === "member" ? "Agregar familiar" : "Agregar tarjeta externa"}</h2>
    </div>
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    {#if editor === "member" || editor === "card"}
      <form aria-labelledby="family-editor-title" onsubmit={editor === "member" ? createMember : createCard}>
        {#if editor === "member"}
          <label class="field narrow" for="family-name">Nombre del familiar
            <input class="input" bind:this={editorInput} id="family-name" name="name" bind:value={name} maxlength="80" placeholder="Ej. Mamá" required />
          </label>
        {:else}
          <label class="field narrow" for="family-card">Alias de la tarjeta
            <input class="input" bind:this={editorInput} id="family-card" name="alias" aria-describedby="family-card-hint" bind:value={alias} maxlength="80" placeholder="Ej. Tarjeta de mamá" required />
            <small id="family-card-hint">Usa un nombre que reconozcas, no el número de la tarjeta.</small>
          </label>
        {/if}
        <div class="family-actions form-actions">
          <button class="btn ghost" type="button" disabled={busy} onclick={closeEditor}>Cancelar</button>
          <button class="btn primary" type="submit" disabled={busy}>{editor === "member" ? "Guardar familiar" : "Guardar tarjeta externa"}</button>
        </div>
      </form>
    {:else if details}
      <form aria-labelledby="family-editor-title" onsubmit={addItem}>
        <div class="fields">
          <label class="field" for="family-concept">Concepto<input class="input" bind:this={editorInput} id="family-concept" name="concept" bind:value={concept} required /></label>
          <label class="field" for="family-amount">Importe<input class="input num" id="family-amount" name="amount" inputmode="decimal" bind:value={amount} required /></label>
          <label class="field" for="family-date">{editor === "subscription" ? "Primer cobro" : "Fecha"}<input class="input" id="family-date" name="date" type="date" bind:value={date} required /></label>
          <label class="field" for="family-method">Método de pago
            <select class="input" id="family-method" name="payment" bind:value={method} required>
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
        {#if editor === "subscription"}
          <div class="family-actions recurrence">
            <label class="field" for="family-frequency">Frecuencia
              <select class="input" id="family-frequency" name="frequency" bind:value={frequency}>
                {#each Object.entries(frequencies) as [value, label]}<option {value}>{label}</option>{/each}
              </select>
            </label>
            <div>
              <label class="auto"><input name="autoPost" type="checkbox" bind:checked={autoPost} /> Registrar automáticamente</label>
              <p class="muted meta">Finanzas registra el gasto; no realiza el cobro.</p>
            </div>
          </div>
        {/if}
        {#if !accounts.length && !details.cards.length}<p class="muted">Agrega una tarjeta externa o crea una cuenta para elegir el método de pago.</p>{/if}
        <div class="family-actions form-actions">
          <button class="btn ghost" type="button" disabled={busy} onclick={closeEditor}>Cancelar</button>
          <button class="btn primary" type="submit" disabled={busy || (!accounts.length && !details.cards.length)}>{editor === "expense" ? "Registrar gasto" : "Guardar suscripción"}</button>
        </div>
      </form>
    {/if}
  </section>
{/if}

{#if loading || (memberId !== undefined && !details && !error)}
  <p class="muted">Cargando gastos familiares…</p>
{:else if details && memberId !== undefined}
  <section class="kpis family-kpis" aria-label="Resumen familiar">
    <Kpi label="Gastado este mes" cents={today ? monthTotal : undefined} value="—" />
    <Kpi label="Suscripciones activas" value={String(details.subscriptions.filter(s => s.nextDate).length)} />
  </section>

  <section class="card" aria-labelledby="family-subscriptions-title">
    <div class="card-h"><h2 id="family-subscriptions-title">Suscripciones</h2><span class="chip">{details.subscriptions.length}</span></div>
    {#if details.subscriptions.length}
      <ul class="list family-list">
        {#each details.subscriptions as subscription (subscription.id)}
          <li class="row family-row">
            <span class="merchant"><Icon name="repeat" /></span>
            <div class="grow">
              <p class="title">{subscription.name}</p>
              <p class="meta">{subscription.paymentLabel}{subscription.frequency ? ` · ${frequencies[subscription.frequency]}` : ""}
                · {subscription.nextDate ? `Próximo cobro: ${dateLabel(subscription.nextDate)}` : "Sin próximo cobro"}
                {subscription.autoPost && subscription.nextDate ? " · Registro automático" : ""}</p>
            </div>
            <b class="num">{money(subscription.amount)}</b>
            {#if subscription.nextDate}
              <div class="family-actions">
                <button class="btn sm" type="button" disabled={busy} onclick={() => register(subscription.id)} aria-label={`Registrar cobro de ${subscription.name}`}>Registrar cobro</button>
                <button class="btn sm ghost" type="button" disabled={busy} onclick={() => stopSubscription(subscription.id)} aria-label={`Detener suscripción de ${subscription.name}`}>Detener</button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {:else}<p class="muted">Todavía no hay suscripciones.</p>{/if}
  </section>

  <section class="card" aria-labelledby="family-expenses-title">
    <div class="card-h"><h2 id="family-expenses-title">Gastos</h2></div>
    {#if details.charges.length}
      <ul class="list family-list">
        {#each details.charges as charge (charge.id)}
          <li class="row family-row">
            <span class="merchant"><Icon name="card" /></span>
            <div class="grow"><p class="title">{charge.name}</p><p class="meta">{dateLabel(charge.date)} · {charge.paymentLabel}{charge.entryId === null ? " · Externo" : ""}</p></div>
            <b class="num">{money(charge.amount)}</b>
          </li>
        {/each}
      </ul>
    {:else}<p class="muted">Todavía no hay gastos registrados.</p>{/if}
  </section>
{/if}

<style>
  .family-topbar :global(.topbar), .family-topbar :global(.actions) { flex-wrap: wrap; }
  .family-context, .family-actions { display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: end; }
  .family-context > .field { flex: 1 1 12rem; max-width: 20rem; }
  .family-context, .editor, .family-kpis, section.card { margin-bottom: var(--space-3); }
  .family-kpis { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .fields { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr)); gap: var(--space-3); }
  .narrow { max-width: 27rem; }
  .form-actions { justify-content: flex-end; margin-top: var(--space-3); }
  .recurrence { margin: var(--space-3) 0; }
  .auto { display: inline-flex; gap: var(--space-2); align-items: center; }
  .family-list { padding: 0; list-style: none; }
  .family-row { flex-wrap: wrap; }
  .family-row .grow { min-width: min(8rem, 100%); overflow-wrap: anywhere; }
  .family-row .merchant { --c: var(--brand); }
  .family-row .num { white-space: nowrap; }
  .status:empty { margin: 0; }
</style>
