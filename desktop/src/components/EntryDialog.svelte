<script lang="ts">
  import { cardLabel } from "../lib/card-number";
  import { accountKind } from "../lib/cards";
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { app, refresh } from "../lib/app.svelte";
  import { entryDialog } from "../lib/dialogs.svelte";
  import { isoDay, money, parseDay } from "../lib/format";
  import { SHOPS, type Shop } from "../lib/marks";
  import { calcCents, parseCents } from "../lib/quick-parse";
  import { remember } from "../lib/undo.svelte";
  import { removeEntry } from "../lib/remove";
  import BrandPicker from "./BrandPicker.svelte";
  import DatePicker from "./DatePicker.svelte";
  import Icon from "./Icon.svelte";

  let dialog: HTMLDialogElement;
  let kind = $state<"gasto" | "ingreso" | "transferencia">("gasto");
  let toId = $state(0);
  let amount = $state(""), payee = $state(""), notes = $state(""), date = $state("");
  let product = $state(""), shop = $state<Shop | null>(null);
  let accountId = $state(0), categoryId = $state<number | null>(null);
  let groups = $state<api.CategoryGroup[]>([]), payees = $state<string[]>([]);
  let error = $state(""), saving = $state(false);
  // Optional goal tag: "" none, "w:ID" a goal, "i:ID" one of its line items.
  let goals = $state<api.WishView[]>([]), tag = $state(""), initialTag = "";
  let categoryTouched = false;
  // Where Presupuesto sets aside the money for debts; paying a card uses it unless another one is chosen.
  let debtCategory = $state<number | null>(null), filledIn = false;

  // Only the open flag triggers this; untrack keeps the 2 s data poll from resetting a half-typed form.
  $effect(() => { if (entryDialog.open) untrack(fill); });
  function fill() {
    const row = entryDialog.row, draft = entryDialog.draft;
    kind = entryDialog.kind; error = ""; saving = false; categoryTouched = !!row;
    amount = row ? (Math.abs(row.amount) / 100).toFixed(2) : draft?.cents ? (draft.cents / 100).toFixed(2) : "";
    payee = row?.payeeName ?? draft?.payee ?? "";
    notes = row?.notes ?? "";
    product = row?.product ?? draft?.product ?? ""; shop = row?.shop ?? draft?.shop ?? null;
    date = row?.date ?? isoDay(draft?.date ?? app.today);
    accountId = row?.accountId ?? draft?.accountId ?? app.accounts.find(a => !a.closed)?.id ?? 0;
    categoryId = row?.categoryId ?? draft?.categoryId ?? null;
    toId = draft?.toId ?? app.accounts.find(a => !a.closed && a.id !== accountId)?.id ?? 0;
    if (row?.transferAccountId) {
      kind = "transferencia";
      categoryId = row.transferCategoryId;
      // `accountId` is always where the money leaves.
      [accountId, toId] = row.amount < 0 ? [row.accountId!, row.transferAccountId] : [row.transferAccountId, row.accountId!];
    }
    api.categoriesGrouped().then(g => groups = g);
    filledIn = false;
    api.suggestBudget().then(s => debtCategory = s.debtCategory).catch(() => debtCategory = null);
    tag = initialTag = row?.wishItemId ? `i:${row.wishItemId}` : row?.wishId ? `w:${row.wishId}` : "";
    // Archived goals are loaded too: movements recorded when a goal was completed stay tagged with it.
    api.wishes(true).then(w => goals = w).catch(() => goals = []);
    if (!dialog.open) dialog.showModal();
  }

  // Cash runs out: one tap fills in everything the wallet holds. An edited expense gives its own amount back first.
  let cashLeft = $derived.by(() => {
    const a = app.accounts.find(a => a.id === accountId), row = entryDialog.row;
    if (kind !== "gasto" || !a || accountKind(a, app.cards.some(c => c.accountId === a.id), app.debit[a.id]) !== "wallet") return 0;
    return a.balance - (row?.accountId === accountId ? row.amount : 0);
  });

  // Only the day is stored, so a purchase made on the cut day after the cut cannot be told apart:
  // remind to check the statement and offer to move it to the next day.
  let card = $derived(app.cards.find(c => c.accountId === accountId && c.terms?.cutDay));
  let onCutDay = $derived.by(() => {
    if (!card || !date) return false;
    const d = parseDay(date), last = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
    return d.getDate() === Math.min(card.terms!.cutDay!, last);
  });
  function afterCut() {
    const d = parseDay(date);
    if (!notes.trim()) notes = `Compra del ${d.getDate()} después del corte`;
    d.setDate(d.getDate() + 1); date = isoDay(d);
  }

  async function suggest() {
    payees = payee.trim() ? await api.payeeSuggestions(payee.trim()) : [];
  }
  async function payeeChosen() {
    if (categoryTouched || !payee.trim()) return;
    const suggested = await api.suggestedCategory(payee.trim());
    if (suggested !== null) categoryId = suggested;
  }

  // Money that leaves or enters the budget can be counted against a category.
  let crosses = $derived(!!app.accounts.find(a => a.id === accountId)?.offBudget !== !!app.accounts.find(a => a.id === toId)?.offBudget);

  $effect(() => {
    const paysCard = entryDialog.open && kind === "transferencia" && !entryDialog.row && crosses && app.cards.some(c => c.accountId === toId), id = debtCategory;
    untrack(() => {
      if (paysCard && categoryId === null && !categoryTouched && id !== null) { categoryId = id; filledIn = true; }
      else if (!paysCard && filledIn) { categoryId = null; filledIn = false; }
    });
  });

  async function saveTransfer(cents: number) {
    if (!toId || toId === accountId) { error = "Elige dos cuentas distintas"; return; }
    saving = true;
    try {
      const row = entryDialog.row;
      const saved = await api.saveTransfer(row?.id ?? null, { from: accountId, to: toId, amount: cents, date, notes: notes.trim(), categoryId: crosses ? categoryId : null });
      if (row) {
        const [from, to] = row.amount < 0 ? [row.accountId!, row.transferAccountId!] : [row.transferAccountId!, row.accountId!];
        remember("Transferencia actualizada", () => api.saveTransfer(saved.id, { from, to, amount: Math.abs(row.amount), date: row.date, notes: row.notes, categoryId: row.transferCategoryId }).then(refresh));
      } else remember(`Transferiste ${money(cents)}`, () => api.deleteEntry(saved.id).then(refresh));
      dialog.close();
      await refresh();
    } catch (err) { error = String(err); } finally { saving = false; }
  }

  // Enter on "2050 - 300" shows the result; the next Enter saves, as with any amount.
  function solve(e: KeyboardEvent) {
    const cents = e.key === "Enter" ? calcCents(amount) : null;
    if (cents === null) return;
    e.preventDefault();
    amount = (cents / 100).toFixed(2); error = "";
  }

  async function save(e: SubmitEvent) {
    if ((e.submitter as HTMLButtonElement | null)?.value !== "save") return;
    e.preventDefault();
    const cents = calcCents(amount) ?? parseCents(amount);
    if (!cents || cents < 0) { error = "Escribe un monto mayor a cero, por ejemplo 1,250.50"; return; }
    if (!accountId) { error = "Primero crea una cuenta"; return; }
    if (kind === "transferencia") { await saveTransfer(cents); return; }
    const input: api.EntryInput = { date, amount: kind === "gasto" ? -cents : cents, accountId, payee: payee.trim(), categoryId, notes: notes.trim(), product: product.trim(), shop };
    const [tagKind, tagId] = tag.split(":"), tagNum = Number(tagId);
    const itemGoal = tagKind === "i" ? goals.find(g => g.items.some(i => i.id === tagNum))?.wish.id ?? null : null;
    const wishId = tagKind === "w" ? tagNum : itemGoal, itemId = tagKind === "i" ? tagNum : null;
    saving = true;
    try {
      const row = entryDialog.row;
      if (row) {
        const before = api.inputOf(row);
        // The tag goes first: if it is refused, the movement is left untouched.
        if (tag !== initialTag) await api.tagEntry(row.id, wishId, itemId);
        await api.updateEntry(row.id, input);
        remember("Movimiento actualizado", () => api.updateEntry(row.id, before).then(() => api.tagEntry(row.id, row.wishId, row.wishItemId)).then(refresh));
      } else {
        const created = await api.addEntry(input);
        if (tag) await api.tagEntry(created.id, wishId, itemId);
        remember(`Agregado: ${input.payee || "Sin comercio"} ${money(input.amount, true)}`, () => api.deleteEntry(created.id).then(refresh));
      }
      dialog.close();
      await refresh();
    } catch (err) { error = String(err); } finally { saving = false; }
  }
  async function remove() {
    saving = true;
    try { await removeEntry(entryDialog.row!); dialog.close(); } catch (err) { error = String(err); } finally { saving = false; }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="tx-title" onclose={() => entryDialog.open = false}>
  <form method="dialog" novalidate onsubmit={save}>
    <div class="dlg-h"><div><h2 id="tx-title">{entryDialog.row ? "Editar movimiento" : "Nuevo movimiento"}</h2><p>Se registra en la cuenta que elijas.</p></div>
      <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      <!-- A movement cannot turn into a transfer, or back: delete it and add the other. -->
      <fieldset class="kind"><legend class="sr">Tipo</legend>
        {#if !entryDialog.row?.transferAccountId}
          <label><input type="radio" bind:group={kind} value="gasto" /><Icon name="down" />Gasto</label>
          <label><input type="radio" bind:group={kind} value="ingreso" /><Icon name="up" />Ingreso</label>
        {/if}
        {#if !entryDialog.row || entryDialog.row.transferAccountId}
          <label><input type="radio" bind:group={kind} value="transferencia" /><Icon name="repeat" />Transferencia</label>
        {/if}
      </fieldset>
      <div>
        <!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
        <label class="amount" style:--chars={Math.max(7, amount.length)}><span>$</span><input bind:value={amount} onkeydown={solve} inputmode="decimal" placeholder="0.00" autocomplete="off" aria-label="Monto" aria-describedby="amount-hint" aria-invalid={!!error || undefined} autofocus /></label>
        <p class="hint" id="amount-hint">Coma para miles, punto para centavos: 1,250.50. También suma y resta: 2050 - 300 y Enter</p>
        {#if cashLeft > 0}<p class="hint" style="margin-top:8px"><button class="btn sm" type="button" onclick={() => { amount = (cashLeft / 100).toFixed(2); error = ""; }}>Me lo gasté todo · <span class="num">{money(cashLeft)}</span></button></p>{/if}
        {#if error}<p class="err" role="alert" style="text-align:center">{error}</p>{/if}
      </div>
      {#if kind === "transferencia"}
        <div class="two">
          <label class="field">Desde<select class="input" bind:value={accountId}>{#each app.accounts.filter(a => !a.closed) as a (a.id)}<option value={a.id}>{cardLabel(a.name, a.lastFour)}</option>{/each}</select></label>
          <label class="field">Hacia<select class="input" bind:value={toId}>{#each app.accounts.filter(a => !a.closed && a.id !== accountId) as a (a.id)}<option value={a.id}>{cardLabel(a.name, a.lastFour)}</option>{/each}</select></label>
          <div class="field">Fecha<DatePicker bind:value={date} label="Fecha" /></div>
        </div>
        {#if crosses}
          <label class="field">Categoría
            <select class="input" bind:value={categoryId} onchange={() => { categoryTouched = true; filledIn = false; }}>
              <option value={null}>Sin categoría</option>
              {#each groups as g (g.id)}<optgroup label={g.name}>{#each g.categories.filter(c => !c.hidden || c.id === categoryId) as c (c.id)}<option value={c.id}>{c.name}</option>{/each}</optgroup>{/each}
            </select></label>
          <p class="hint">Sale del presupuesto: con categoría, se descuenta de ella.</p>
        {:else}<p class="hint">No cuenta como gasto ni como ingreso.</p>{/if}
      {:else}
      <div class="two">
        <label class="field">Cuenta<select class="input" bind:value={accountId}>{#each app.accounts.filter(a => !a.closed) as a (a.id)}<option value={a.id}>{cardLabel(a.name, a.lastFour)}</option>{/each}</select></label>
        <div class="field">Fecha<DatePicker bind:value={date} label="Fecha" /></div>
        {#if onCutDay}<p class="hint" role="status" style="grid-column:1/-1;text-align:left">Es el día de corte de {card!.name}. Revisa tu estado de cuenta: si esta compra no entró, regístrala un día después.
          <button class="btn sm ghost" type="button" onclick={afterCut}>Fue después del corte</button></p>{/if}
        <label class="field">Comercio<input class="input" bind:value={payee} list="payee-list" placeholder="¿Dónde?" oninput={suggest} onchange={payeeChosen} /></label>
        <label class="field">Categoría
          <select class="input" bind:value={categoryId} onchange={() => categoryTouched = true}>
            <option value={null}>Sin categoría</option>
            {#each groups as g (g.id)}<optgroup label={g.name}>{#each g.categories.filter(c => !c.hidden || c.id === categoryId) as c (c.id)}<option value={c.id}>{c.name}</option>{/each}</optgroup>{/each}
          </select></label>
      </div>
      {/if}
      {#if kind === "gasto" || (kind === "ingreso" && (product || shop))}
        {#if kind === "gasto"}<BrandPicker of="shop" name={payee} onpick={label => { payee = label; void payeeChosen(); }} />{/if}
        <div class="two">
          <label class="field"><span>Producto <span class="opt">· opcional</span></span><input class="input" bind:value={product} placeholder="¿Qué compraste?" autocomplete="off" /></label>
          <label class="field">Dónde lo compraste<select class="input" bind:value={shop}><option value={null}>Según el comercio</option>{#each Object.entries(SHOPS) as [id, s] (id)}<option value={id}>{s.label}</option>{/each}</select></label>
        </div>
      {/if}
      <datalist id="payee-list">{#each payees as p (p)}<option value={p}></option>{/each}</datalist>
      {#if goals.length && kind !== "transferencia"}
        <label class="field"><span>Meta <span class="opt">· opcional, para un viaje o un plan</span></span><select class="input" bind:value={tag}>
          <option value="">Ninguna</option>
          {#each goals.filter(g => !g.wish.archived || tag === `w:${g.wish.id}` || g.items.some(i => tag === `i:${i.id}`)) as g (g.wish.id)}
            <optgroup label={g.wish.name}>
              <option value="w:{g.wish.id}">{g.wish.name} (sin partida)</option>
              {#each g.items as it (it.id)}<option value="i:{it.id}">{g.wish.name} · {it.name}</option>{/each}
            </optgroup>
          {/each}
        </select></label>
      {/if}
      <label class="field"><span>Notas <span class="opt">· opcional</span></span><textarea class="input" bind:value={notes} placeholder="Algo para recordar"></textarea></label>
    </div>
    <div class="dlg-f">{#if entryDialog.row}<button class="btn ghost del" type="button" disabled={saving} onclick={remove}><Icon name="trash" />Eliminar</button>{:else}<span class="left"><kbd>esc</kbd> para cerrar</span>{/if}
      <button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button>
      <button class="btn primary" value="save" disabled={saving}>{entryDialog.row ? "Guardar" : "Agregar"} {kind}</button></div>
  </form>
</dialog>
