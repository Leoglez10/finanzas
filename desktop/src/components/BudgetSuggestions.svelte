<script lang="ts">
  // The month proposed from debts, payments due and habits. Every amount can be changed or left out before applying.
  import type { BudgetSuggestion, SomeoneElse, SuggestedCategory } from "../lib/api";
  import { categoryColor, money } from "../lib/format";
  import { toast } from "../lib/undo.svelte";
  import Icon from "./Icon.svelte";

  type Change = { id: number; before: number; after: number };
  let { suggestion, toBudget, title, hidden, onapply }: { suggestion: BudgetSuggestion; toBudget: number; title: string; hidden: boolean; onapply: (changes: Change[]) => Promise<void> } = $props();

  // By category: what was typed instead of the proposal, and what was left out.
  let typed = $state<Record<number, string>>({}), out = $state<Record<number, boolean>>({}), busy = $state(false);
  const proposed = (c: SuggestedCategory) => c.after - c.before;
  const amount = (c: SuggestedCategory) => {
    const text = (typed[c.categoryId] ?? "").replace(/[$,\s]/g, "");
    return typed[c.categoryId] === undefined ? proposed(c) : /^\d+(\.\d{1,2})?$/.test(text) ? Math.round(Number(text) * 100) : null;
  };
  let chosen = $derived(suggestion.categories.filter(c => !out[c.categoryId]));
  let total = $derived(chosen.reduce((s, c) => s + (amount(c) ?? 0), 0));
  let wrong = $derived(chosen.some(c => amount(c) === null));
  const listed = (list: SomeoneElse[]) => list.map(o => `${o.name} ${money(o.amount)} (${o.who})`).join(" · ");

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    if (wrong) { toast("Escribe montos válidos, por ejemplo 800 o 800.50"); return; }
    const changes = chosen.map(c => ({ id: c.categoryId, before: c.before, after: c.before + amount(c)! })).filter(c => c.after !== c.before);
    if (!changes.length) return;
    busy = true;
    try { await onapply(changes); typed = {}; out = {}; } finally { busy = false; }
  }
</script>

<article class="card suggestions" {hidden}>
  <form novalidate onsubmit={submit}>
    <div class="card-h"><h2>{title}</h2>
      {#if suggestion.categories.length}<button class="btn primary" disabled={busy || !total || wrong}><Icon name="check" />Aplicar {money(total)}</button>{/if}</div>
    {#if suggestion.short > 0}<p class="note warn"><Icon name="alert" />Te faltan {money(suggestion.short)} para cubrir todo. Lo más urgente va primero.</p>{/if}
    {#if total > Math.max(0, toBudget)}<p class="note warn" role="status"><Icon name="alert" />Es más de lo que tienes por asignar ({money(Math.max(0, toBudget))}).</p>{/if}
    <div class="list">
      {#each suggestion.categories as c (c.categoryId)}
        <div class="row" class:out={out[c.categoryId]} style="--c:{categoryColor(c.categoryId)}">
          <input type="checkbox" checked={!out[c.categoryId]} aria-label="Incluir {c.name}" onchange={e => out[c.categoryId] = !e.currentTarget.checked} />
          <div class="grow"><p class="title"><i></i>{c.name}</p>
            {#each c.parts as p (p.text)}<p class="meta">{#if c.parts.length > 1}<b class="num">{money(p.amount)}</b> · {/if}{p.text}</p>{/each}</div>
          <input class="input num" inputmode="decimal" aria-label="Apartar para {c.name}" aria-invalid={amount(c) === null} disabled={out[c.categoryId]} value={typed[c.categoryId] ?? (proposed(c) / 100).toFixed(2)}
            onfocus={e => e.currentTarget.select()} oninput={e => typed[c.categoryId] = e.currentTarget.value} />
        </div>
      {/each}
      {#each suggestion.unplaced as u (u.text)}
        <div class="row"><div class="grow"><p class="title">{u.name}</p><p class="meta">{u.text}. Sin categoría donde apartarlo: {u.name && u.text.startsWith(`${u.name}:`) ? "crea una que se llame “Deudas”" : "ponle una al pago"}.</p></div><b class="num">{money(u.amount)}</b></div>
      {/each}
      {#if !suggestion.categories.length && !suggestion.unplaced.length && !suggestion.short}<p class="muted">Lo que debes y lo que vence este mes ya está apartado.</p>{/if}
    </div>
    {#if suggestion.covered.length}<p class="aside"><b>No lo pagas tú:</b> {listed(suggestion.covered)}</p>{/if}
    {#if suggestion.receivable.length}<p class="aside"><b>Te deben:</b> {suggestion.receivable.map(o => `${o.who} ${money(o.amount)}`).join(" · ")}. No se cuenta hasta que te paguen.</p>{/if}
    {#if !suggestion.historyMonths}<p class="aside">Con un mes completo de movimientos también te sugeriré lo que sueles gastar.</p>{/if}
  </form>
</article>

<style>
  .card-h .btn { margin-left: auto; }
  .row .input { width: 120px; flex: none; min-height: 34px; text-align: right; }
  .row .input[aria-invalid="true"] { border-color: var(--expense); }
  .row .title { display: flex; align-items: center; gap: 10px; }
  .row .title i { width: 10px; height: 10px; border-radius: 50%; background: var(--c); flex: none; }
  .out .grow { opacity: .5; }
  .aside { margin-top: var(--space-3); font-size: var(--text-md); color: var(--muted); }
  .note { display: flex; align-items: center; gap: var(--space-2); font-size: var(--text-md); margin-bottom: var(--space-2); }
  .note :global(svg) { color: var(--warn); flex: none; }
</style>
