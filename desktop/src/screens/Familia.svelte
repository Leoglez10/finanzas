<script lang="ts">
  import { onMount, tick } from "svelte";
  import Topbar from "../components/Topbar.svelte";
  import Kpi from "../components/Kpi.svelte";
  import Icon from "../components/Icon.svelte";
  import Merchant from "../components/Merchant.svelte";
  import { markOf } from "../lib/marks";
  import FamilySplit from "../components/FamilySplit.svelte";
  import FamilySubscriptionDialog from "../components/FamilySubscriptionDialog.svelte";
  import * as api from "../lib/api";
  import { app, refresh } from "../lib/app.svelte";
  import { emptySplit, familyPayment, parseSplit, splitForm, familyMonthTotal, familyOwed, validateFamilyAlias, duplicateCard } from "../lib/family";
  import { cardLabel, parseLastFour } from "../lib/card-number";
  import { dueChip, every, longDate, opens, recording } from "../lib/details";
  import { openDetail } from "../lib/dialogs.svelte";
  import { money, parseDay } from "../lib/format";
  import { parseCents } from "../lib/quick-parse";
  import { off } from "../lib/views.svelte";

  let members = $state<api.FamilyMember[]>([]);
  let details = $state<api.FamilyDetails | null>(null);
  const requestedMember = Number(new URLSearchParams(app.route.split("?")[1] ?? "").get("familiar"));
  let memberId = $state<number | undefined>(requestedMember > 0 ? requestedMember : undefined);
  let name = $state("");
  let alias = $state("");
  let lastFour = $state("");
  let editingCardId = $state<number | null>(null);
  let cash = $state(false);
  let split = $state(emptySplit());
  let concept = $state("");
  let method = $state("");
  let amount = $state("");
  let date = $state("");
  let today = $state("");
  type Editor = "expense" | "subscription" | "member" | "card" | "charge";
  let editor = $state<Editor | null>(null);
  let editorInput = $state<HTMLInputElement>();
  let editorTrigger: HTMLButtonElement | undefined;
  async function openEditor(next: Editor, trigger: HTMLButtonElement) {
    notice = "";
    if (editor !== next && (next === "expense" || next === "subscription")) {
      frequency = "monthly";
      autoPost = false;
      split = emptySplit();
    }
    editorTrigger = trigger;
    editor = next;
    error = "";
    await tick();
    editorInput?.focus();
  }
  async function closeEditor() {
    editor = null;
    error = "";
    name = alias = concept = amount = "";
    lastFour = "";
    editingCardId = null;
    editingMember = false;
    editingCharge = null;
    cash = false;
    split = emptySplit();
    frequency = "monthly";
    autoPost = false;
    date = today;
    await tick();
    if (!busy) restoreFocus();
  }

  function restoreFocus() {
    if (editorTrigger?.isConnected) editorTrigger.focus();
    else document.getElementById("family-person")?.focus();
    editorTrigger = undefined;
  }
  let frequency = $state<api.Frequency>("monthly");
  let autoPost = $state(false);
  let busy = $state(false);
  let loading = $state(true);
  let error = $state("");
  let notice = $state("");
  let revision = $state(0);
  let editingMember = $state(false);
  let editingCharge = $state<api.FamilyCharge | null>(null);
  let reimburseAccount = $state("");

  function editMember(trigger: HTMLButtonElement) {
    void openEditor("member", trigger);
    editingMember = true;
    name = members.find(m => m.id === memberId)?.name ?? "";
  }
  function removeMember() {
    const id = memberId;
    if (id === undefined) return;
    void run(async () => {
      await api.deleteFamilyMember(id);
      editingMember = false;
      await closeEditor();
      details = null; memberId = undefined;
      notice = "Familiar eliminado";
    });
  }
  function editCharge(charge: api.FamilyCharge, trigger: HTMLButtonElement) {
    void openEditor("charge", trigger);
    editingCharge = charge;
    concept = charge.name; date = charge.date; amount = (charge.amount / 100).toFixed(2);
    split = splitForm(charge);
    reimburseAccount = "";
  }
  function saveCharge(event: SubmitEvent) {
    event.preventDefault();
    const id = memberId, charge = editingCharge;
    if (id === undefined || !charge) return;
    void run(async () => {
      const cents = parseCents(amount);
      if (!concept.trim()) throw new Error("Escribe el concepto.");
      if (!cents || cents <= 0) throw new Error("Escribe un importe mayor que cero.");
      await api.updateFamilyCharge(id, charge.id, { date, name: concept.trim(), amount: cents,
        ...(charge.entryId === null ? { split: parseSplit(split, id, cents) } : {}) });
      notice = "Gasto actualizado";
      await closeEditor();
      await refresh();
    });
  }
  function removeCharge() {
    const id = memberId, charge = editingCharge;
    if (id === undefined || !charge) return;
    void run(async () => {
      await api.deleteFamilyCharge(id, charge.id);
      notice = "Gasto eliminado";
      await closeEditor();
      await refresh();
    });
  }
  function setPaid(charge: api.FamilyCharge, paid: boolean, accountId: number | null = null) {
    const id = memberId;
    if (id === undefined) return;
    void run(async () => {
      await api.setFamilyReimbursed(id, charge.id, paid ? { date: today, accountId } : null);
      notice = paid ? "Marcado como pagado" : "Marcado como pendiente";
      if (editor === "charge") await closeEditor();
      await refresh();
    });
  }
  let selectedSubscription = $state<api.FamilySubscription | null>(null);
  let subscriptionTrigger: HTMLButtonElement | undefined;
  const accounts = $derived(app.accounts.filter(account => !account.closed));
  const monthTotal = $derived(familyMonthTotal(details?.charges ?? [], today.slice(0, 7)));
  const frequencies: Record<api.Frequency, string> = { daily: "Diaria", weekly: "Semanal", monthly: "Mensual", yearly: "Anual" };
  const parts = (shares: api.FamilyShare[]) => shares.map(s => `${s.memberId === null ? "Tú" : members.find(m => m.id === s.memberId)?.name ?? "Familiar"} ${money(s.amount)}`).join(" · ");
  const dateLabel = (value: string) => value.split("-").reverse().join("/");

  function openSubscription(subscription: api.FamilySubscription, trigger: HTMLButtonElement) {
    if (!trigger.isConnected || busy || selectedSubscription) return;
    subscriptionTrigger = trigger;
    selectedSubscription = subscription;
  }

  async function closeSubscription() {
    selectedSubscription = null;
    await tick();
    // WebKit keeps painting the caret of the removed dialog input over the list.
    getSelection()?.removeAllRanges();
    if (subscriptionTrigger?.isConnected) subscriptionTrigger.focus();
    else document.getElementById("family-person")?.focus();
    subscriptionTrigger = undefined;
  }

  function showSubscription(s: api.FamilySubscription, row: HTMLElement) {
    if (busy) return;
    const trigger = row.querySelector("button")!, member = members.find(m => m.id === memberId)?.name;
    openDetail({
      name: s.name, mark: markOf({ name: s.name, fallback: "repeat" }), cents: s.amount, chip: s.nextDate ? dueChip(s.nextDate, app.today, "Se cobra") : { text: "Detenida" },
      facts: [
        [s.nextDate && parseDay(s.nextDate) < app.today ? "Se debía pagar" : "Próximo cobro", s.nextDate && longDate(s.nextDate, app.today)],
        ["Se cobra", s.frequency && every(s.frequency)],
        [s.cardId === null ? "Para" : "Lo paga", member],
        ["Sale de", s.paymentLabel],
        ["Se reparte", parts(s.shares)],
        ["Registro", s.nextDate && recording(s.autoPost)],
      ],
      actions: [
        { label: "Editar", icon: "edit", run: () => openSubscription(s, trigger) },
        ...(s.nextDate ? [{ label: "Registrar cobro", icon: "check", primary: true, run: () => register(s.id) }] : []),
      ],
    });
  }
  function showCharge(c: api.FamilyCharge, row: HTMLElement) {
    if (busy) return;
    const trigger = row.querySelector("button")!, own = c.entryId !== null;
    openDetail({
      name: c.name, mark: markOf({ name: c.name, fallback: "card" }), cents: c.amount, chip: own ? c.reimbursedDate ? { text: "Te lo pagó", tone: "ok" } : { text: "Te lo debe", tone: "warn" } : null,
      facts: [
        ["Fecha", longDate(c.date, app.today)],
        ["Lo pagó", own ? "Tú" : members.find(m => m.id === c.memberId)?.name],
        ["Salió de", c.paymentLabel],
        ["Se reparte", parts(c.shares)],
        ["Te pagó el", c.reimbursedDate && longDate(c.reimbursedDate, app.today)],
      ],
      actions: [
        { label: "Editar", icon: "edit", run: () => editCharge(c, trigger) },
        ...(own && !c.reimbursedDate ? [{ label: "Me lo pagó", icon: "check", primary: true, run: () => editCharge(c, trigger) }] : []),
      ],
    });
  }

  onMount(() => { void api.today().then(value => { today = date = value; }).catch(report); });
  function report(err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    if (message.includes("UNIQUE constraint failed: family_card.member_id, family_card.alias")) {
      error = duplicateCard;
    } else if (/constraint failed|SQLITE_/i.test(message)) {
      error = "No se pudo completar la operación. Revisa los datos e inténtalo de nuevo.";
    } else {
      error = message;
    }
    if (editor === "card" && error === duplicateCard) editorInput?.select();
  }

  function escapeEditor(event: KeyboardEvent) {
    if (event.key === "Escape" && !event.isComposing && !event.defaultPrevented && editor && !busy
      && event.target instanceof Element && event.target.closest(".editor")) {
      event.preventDefault();
      void closeEditor();
    }
  }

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
    editorTrigger = undefined;
    notice = error = name = "";
    frequency = "monthly";
    autoPost = false;
    details = null;
    method = "";
    concept = amount = alias = lastFour = "";
    editingCardId = null;
    date = today;
    memberId = id;
  }

  async function run(work: () => Promise<void>) {
    if (busy) return;
    busy = true; error = ""; notice = "";
    try { await work(); revision += 1; }
    catch (err) { report(err); }
    finally {
      busy = false;
      await tick();
      if (!editor && editorTrigger) restoreFocus();
    }
  }

  function createMember(event: SubmitEvent) {
    event.preventDefault();
    void run(async () => {
      if (!name.trim()) throw new Error("Escribe el nombre del familiar.");
      if (editingMember && memberId !== undefined) {
        await api.renameFamilyMember(memberId, name.trim());
        notice = "Nombre actualizado";
        await closeEditor();
        return;
      }
      const member = await api.addFamilyMember(name.trim());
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
      const label = validateFamilyAlias(alias, details?.cards ?? [], editingCardId ?? undefined);
      const digits = cash ? null : parseLastFour(lastFour);
      const card = editingCardId === null
        ? cash ? await api.addFamilyCash(id, label) : await api.addFamilyCard(id, label, digits)
        : await api.updateFamilyCard(id, editingCardId, label, digits);
      if (details) details.cards = editingCardId === null
        ? [...details.cards, card]
        : details.cards.map(existing => existing.id === card.id ? card : existing);
      if (editingCardId === null) method = `external:${card.id}`;
      notice = editingCardId === null
        ? `«${card.alias}» se guardó y quedó seleccionado como método de pago.`
        : `«${card.alias}» se actualizó.`;
      await closeEditor();
    });
  }

  function editCard(card: api.FamilyCard, trigger: HTMLButtonElement) {
    void openEditor("card", trigger);
    alias = card.alias;
    lastFour = card.lastFour ?? "";
    editingCardId = card.id;
    cash = card.cash;
  }

  function removeCard() {
    const id = memberId, card = details?.cards.find(c => c.id === editingCardId);
    if (id === undefined || !card) return;
    void run(async () => {
      await api.deleteFamilyCard(id, card.id);
      if (details) details.cards = details.cards.filter(c => c.id !== card.id);
      if (method === `external:${card.id}`) method = "";
      notice = `«${card.alias}» se eliminó.`;
      await closeEditor();
    });
  }

  function addItem(event: SubmitEvent) {
    event.preventDefault();
    const id = memberId;
    if (id === undefined) return;
    const payment = familyPayment(method);
    const draftName = concept.trim();
    const draftDate = date;
    const draftKind = editor;
    void run(async () => {
      if (!draftName) throw new Error("Escribe el concepto.");
      const cents = parseCents(amount);
      if (!cents || cents <= 0) throw new Error("Escribe un importe mayor que cero.");
      if (!payment) throw new Error("Selecciona un método de pago.");
      const draft = { name: draftName, amount: cents, payment, ...(payment.kind === "external" ? { split: parseSplit(split, id, cents) } : {}) };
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

<svelte:window onkeydown={escapeEditor} />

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
        onclick={e => { editingMember = false; name = ""; openEditor("member", e.currentTarget); }}><Icon name="plus" /> Familiar</button>
      <button class="btn ghost" type="button" disabled={busy} onclick={e => editMember(e.currentTarget)}><Icon name="edit" /> Editar</button>
      {#if details}
        <button class="btn" type="button" disabled={busy} aria-expanded={editor === "card"}
          onclick={e => { editingCardId = null; cash = false; alias = lastFour = ""; openEditor("card", e.currentTarget); }}><Icon name="card" /> Tarjeta o efectivo</button>
      {/if}
    </div>
    {#if details}
      <div class="cards-summary">
        <span class="muted">Tarjetas y efectivo ({details.cards.length})</span>
        {#each details.cards as card (card.id)}
          <button class="card-alias card-edit" type="button" disabled={busy} aria-label={`Editar ${cardLabel(card.alias, card.lastFour)}`}
            onclick={event => editCard(card, event.currentTarget)}><Icon name={card.cash ? "wallet" : "card"} />{cardLabel(card.alias, card.lastFour)}</button>
        {:else}
          <span class="muted">Sin tarjetas ni efectivo guardados</span>
        {/each}
      </div>
    {/if}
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
      <h2 id="family-editor-title">{editor === "expense" ? "Registrar gasto" : editor === "subscription" ? "Nueva suscripción" : editor === "charge" ? "Editar gasto" : editor === "member" ? (editingMember ? "Editar familiar" : "Agregar familiar") : editingCardId === null ? "Agregar tarjeta o efectivo" : cash ? "Editar efectivo" : "Editar tarjeta externa"}</h2>
    </div>
    {#if error}<p id="family-error" class="err" role="alert">{error}</p>{/if}
    {#if editor === "member" || editor === "card"}
      <form class="compact" aria-labelledby="family-editor-title" onsubmit={editor === "member" ? createMember : createCard}>
        {#if editor === "member"}
          <label class="field narrow" for="family-name">Nombre del familiar
            <input class="input" bind:this={editorInput} id="family-name" name="name" bind:value={name} maxlength="80" placeholder="Ej. Mamá" required />
          </label>
        {:else}
          {#if editingCardId === null}
            <label class="field narrow" for="family-card-kind">Tipo
              <select class="input" id="family-card-kind" value={cash ? "cash" : "card"} onchange={e => cash = e.currentTarget.value === "cash"}>
                <option value="card">Tarjeta</option><option value="cash">Efectivo</option>
              </select>
            </label>
          {/if}
          <label class="field narrow" for="family-card">{cash ? "Nombre" : "Alias de la tarjeta"}
            <input class="input" bind:this={editorInput} id="family-card" name="alias" aria-invalid={error && !error.includes("últimos 4 dígitos") ? "true" : undefined} aria-describedby={error ? "family-card-hint family-error" : "family-card-hint"} oninput={() => error = ""} bind:value={alias} maxlength="80" placeholder={cash ? "Ej. Cartera de mamá" : "Ej. Tarjeta de mamá"} required />
            <small id="family-card-hint">{cash ? "Usa un nombre que reconozcas." : "Usa un nombre que reconozcas. No escribas el número completo."}</small>
          </label>
          {#if !cash}
          <label class="field narrow" for="family-card-last-four">Últimos 4 dígitos (opcional)
            <input class="input num" id="family-card-last-four" name="lastFour" inputmode="numeric" autocomplete="off"
              aria-invalid={error.includes("últimos 4 dígitos") ? "true" : undefined} aria-describedby={error.includes("últimos 4 dígitos") ? "family-card-last-four-hint family-error" : "family-card-last-four-hint"}
              oninput={() => error = ""} bind:value={lastFour} placeholder="Ej. 0042" />
            <small id="family-card-last-four-hint">Solo los cuatro dígitos finales; puedes dejarlo vacío.</small>
          </label>
          {/if}
        {/if}
        <div class="family-actions form-actions">
          {#if editor === "member" && editingMember}<button class="btn ghost" type="button" disabled={busy} onclick={removeMember}><Icon name="trash" /> Eliminar familiar</button>{/if}
          {#if editor === "card" && editingCardId !== null}<button class="btn ghost" type="button" disabled={busy} onclick={removeCard}><Icon name="trash" /> Eliminar</button>{/if}
          <button class="btn ghost" type="button" disabled={busy} onclick={closeEditor}>Cancelar</button>
          <button class="btn primary" type="submit" disabled={busy}>{editor === "member" ? "Guardar familiar" : editingCardId === null ? "Guardar" : "Guardar cambios"}</button>
        </div>
      </form>
    {:else if editor === "charge" && editingCharge}
      <form aria-labelledby="family-editor-title" onsubmit={saveCharge}>
        <div class="fields">
          <label class="field" for="family-charge-concept">Concepto<input class="input" bind:this={editorInput} id="family-charge-concept" bind:value={concept} required /></label>
          <label class="field" for="family-charge-amount">Importe<input class="input num" id="family-charge-amount" inputmode="decimal" bind:value={amount} required /></label>
          <label class="field" for="family-charge-date">Fecha<input class="input" id="family-charge-date" type="date" bind:value={date} required /></label>
          {#if editingCharge.entryId !== null && !editingCharge.reimbursedDate}
            <label class="field" for="family-charge-back">Si ya te lo pagó, ¿a dónde llegó?
              <select class="input" id="family-charge-back" bind:value={reimburseAccount}>
                <option value="">No registrar el ingreso</option>
                {#each accounts as account (account.id)}<option value={String(account.id)}>{cardLabel(account.name, account.lastFour)}</option>{/each}
              </select>
            </label>
          {/if}
        </div>
        {#if editingCharge.entryId === null && memberId !== undefined}<FamilySplit bind:form={split} payerId={memberId} {amount} disabled={busy} />{/if}
        <div class="family-actions form-actions">
          <button class="btn ghost" type="button" disabled={busy} onclick={removeCharge}><Icon name="trash" /> Eliminar</button>
          {#if editingCharge.entryId !== null}
            {#if editingCharge.reimbursedDate}<button class="btn" type="button" disabled={busy} onclick={() => setPaid(editingCharge!, false)}>Marcar pendiente</button>
            {:else}<button class="btn" type="button" disabled={busy} onclick={() => setPaid(editingCharge!, true, Number(reimburseAccount) || null)}><Icon name="check" /> Me lo pagó</button>{/if}
          {/if}
          <button class="btn ghost" type="button" disabled={busy} onclick={closeEditor}>Cancelar</button>
          <button class="btn primary" type="submit" disabled={busy}>Guardar cambios</button>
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
                  {#each accounts as account (account.id)}<option value={`personal:${account.id}`}>{cardLabel(account.name, account.lastFour)}</option>{/each}
                </optgroup>
              {/if}
              {#if details.cards.length}
                <optgroup label="Tarjetas y efectivo del familiar">
                  {#each details.cards as card (card.id)}<option value={`external:${card.id}`}>{cardLabel(card.alias, card.lastFour)}</option>{/each}
                </optgroup>
              {/if}
            </select>
          </label>
        </div>
        {#if method.startsWith("external:") && memberId !== undefined}<FamilySplit bind:form={split} payerId={memberId} {amount} disabled={busy} />{/if}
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
        {#if !accounts.length && !details.cards.length}<p class="muted">Agrega una tarjeta o efectivo del familiar, o crea una cuenta para elegir el método de pago.</p>{/if}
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
  <section class="kpis family-kpis" aria-label="Resumen familiar" hidden={off("totales")}>
    <Kpi label="Gastado este mes" cents={today ? monthTotal : undefined} value="—" />
    <Kpi tone="warn" label="Te debe" cents={familyOwed(details.charges)} />
    <Kpi label="Suscripciones activas" value={String(details.subscriptions.filter(s => s.nextDate).length)} />
  </section>

  <div class="layout">
  <section class="card" aria-labelledby="family-subscriptions-title" hidden={off("suscripciones")}>
    <div class="card-h"><h2 id="family-subscriptions-title">Suscripciones</h2><span class="chip">{details.subscriptions.length}</span></div>
    {#if details.subscriptions.length}
      <ul class="list family-list">
        {#each details.subscriptions as subscription (subscription.id)}
          <li class="row family-row" use:opens={row => showSubscription(subscription, row)}>
            <Merchant mark={markOf({ name: subscription.name, fallback: "repeat" })} />
            <div class="grow">
              <p class="title"><button class="edit-name" type="button" title="Ver la suscripción" aria-haspopup="dialog">{subscription.name}</button></p>
              <p class="meta">{subscription.paymentLabel}{subscription.frequency ? ` · ${frequencies[subscription.frequency]}` : ""}
                · {subscription.nextDate ? `Próximo cobro: ${dateLabel(subscription.nextDate)}` : "Sin próximo cobro"}
                {subscription.autoPost && subscription.nextDate ? " · Registro automático" : ""}</p>
              {#if subscription.shares.length}<p class="meta">{parts(subscription.shares)}</p>{/if}
            </div>
            <b class="num">{money(subscription.amount)}</b>
            {#if subscription.nextDate}
              <div class="family-actions">
                <button class="btn sm" type="button" disabled={busy} onclick={() => register(subscription.id)} aria-label={`Registrar cobro de ${subscription.name}`}>Registrar cobro</button>
                <button class="btn sm ghost" type="button" disabled={busy} onclick={() => stopSubscription(subscription.id)} aria-label={`Detener suscripción de ${subscription.name}`}>Detener</button>
              </div>
            {/if}
            <button class="btn icon sm ghost" type="button" title="Editar" disabled={busy} aria-label={`Editar ${subscription.name}`} onclick={e => openSubscription(subscription, e.currentTarget)}><Icon name="edit" /></button>
          </li>
        {/each}
      </ul>
    {:else}<p class="muted">Todavía no hay suscripciones.</p>{/if}
  </section>

  <section class="card" aria-labelledby="family-expenses-title" hidden={off("gastos")}>
    <div class="card-h"><h2 id="family-expenses-title">Gastos</h2></div>
    {#if details.charges.length}
      <ul class="list family-list">
        {#each details.charges as charge (charge.id)}
          <li class="row family-row" use:opens={row => showCharge(charge, row)}>
            <Merchant mark={markOf({ name: charge.name, fallback: "card" })} />
            <div class="grow"><p class="title"><button class="edit-name" type="button" title="Ver el gasto" aria-haspopup="dialog">{charge.name}</button></p>
              <p class="meta">{dateLabel(charge.date)} · {charge.paymentLabel}{charge.entryId === null ? " · Externo" : ""}{charge.reimbursedDate ? ` · Te pagó el ${dateLabel(charge.reimbursedDate)}` : ""}</p>
              {#if charge.shares.length}<p class="meta">{parts(charge.shares)}</p>{/if}</div>
            <b class="num">{money(charge.amount)}</b>
            {#if charge.entryId !== null && !charge.reimbursedDate}<button class="btn sm ghost" type="button" disabled={busy} onclick={e => editCharge(charge, e.currentTarget)} aria-label={`Marcar ${charge.name} como pagado`}>Me lo pagó</button>{/if}
            <button class="btn icon sm ghost" type="button" title="Editar" disabled={busy} aria-label={`Editar ${charge.name}`} onclick={e => editCharge(charge, e.currentTarget)}><Icon name="edit" /></button>
          </li>
        {/each}
      </ul>
    {:else}<p class="muted">Todavía no hay gastos registrados.</p>{/if}
  </section>

  {#if details.covered.length}
    <section class="card" aria-labelledby="family-covered-title" hidden={off("cubierto")}>
      <div class="card-h"><h2 id="family-covered-title">Lo que le cubren</h2></div>
      <ul class="list family-list">
        {#each details.covered as c, i (i)}
          <li class="row family-row">
            <Merchant mark={markOf({ name: c.name, fallback: c.subscription ? "repeat" : "card" })} />
            <div class="grow"><p class="title">{c.name}</p>
              <p class="meta">Cubierto por {c.payer}{c.date ? ` · ${c.subscription ? "Próximo cobro: " : ""}${dateLabel(c.date)}` : ""} · Total {money(c.total)}</p></div>
            <b class="num">{money(c.amount)}</b>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
  </div>
{/if}

{#if selectedSubscription && memberId !== undefined}
  <FamilySubscriptionDialog subscription={selectedSubscription} {memberId} {accounts} cards={details?.cards ?? []}
    onClose={closeSubscription}
    onSaved={deleted => {
      if (deleted) subscriptionTrigger = undefined;
      notice = deleted ? "Suscripción eliminada. Los cobros anteriores se conservaron." : "Suscripción actualizada.";
      revision += 1;
    }} />
{/if}

<style>
  .family-topbar :global(.topbar), .family-topbar :global(.actions) { flex-wrap: wrap; }
  .family-context, .family-actions { display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: end; }
  .family-context > .field { flex: 1 1 12rem; max-width: 20rem; }
  .family-context, .editor, .family-kpis, section.card { margin-bottom: var(--space-3); }
  .family-kpis { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .fields { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr)); gap: var(--space-3); }
  .narrow { max-width: 27rem; }
  .form-actions { justify-content: flex-end; margin-top: var(--space-3); }
  .recurrence { margin: var(--space-3) 0; }
  .auto { display: inline-flex; gap: var(--space-2); align-items: center; }
  .family-list { padding: 0; list-style: none; }
  .family-row { flex-wrap: wrap; }
  .family-row .grow { min-width: min(8rem, 100%); overflow-wrap: anywhere; }
  .family-row .num { white-space: nowrap; }
  .cards-summary, .card-alias { display: flex; align-items: center; gap: var(--space-2); flex-wrap: wrap; }
  .cards-summary { flex-basis: 100%; margin-top: var(--space-2); column-gap: var(--space-3); }
  .card-alias, .status { overflow-wrap: anywhere; }
  .card-edit { padding: 0; border: 0; color: inherit; background: none; font: inherit; text-align: left; cursor: pointer; }
  .card-edit:hover { text-decoration: underline; text-underline-offset: .15em; }
  .compact .form-actions { justify-content: flex-start; }
  .status:empty { display: none; }
  .status:not(:empty) { margin-bottom: var(--space-3); }
</style>
