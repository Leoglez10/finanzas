<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../lib/api";
  import { parseSplit, type SplitForm } from "../lib/family";
  import { money } from "../lib/format";
  import { parseCents } from "../lib/quick-parse";

  // Whose an expense paid by a family member is. What nobody is given belongs to the payer.
  let { form = $bindable(), payerId, amount, disabled = false }: { form: SplitForm; payerId: number; amount: string; disabled?: boolean } = $props();
  let members = $state<api.FamilyMember[]>([]);
  let groups = $state<api.CategoryGroup[]>([]);
  let error = $state("");
  onMount(() => {
    Promise.all([api.familyMembers(), api.categoriesGrouped()])
      .then(([m, g]) => { members = m; groups = g.filter(group => !group.isIncome); })
      .catch(e => error = String(e));
  });
  let payer = $derived(members.find(m => m.id === payerId)?.name ?? "quien paga");
  let hasMine = $derived((parseCents(form.mine) ?? 0) > 0);
  let summary = $derived.by(() => {
    const total = parseCents(amount) ?? 0;
    if (total <= 0) return "";
    try {
      const left = total - parseSplit(form, payerId, total).shares.reduce((sum, s) => sum + s.amount, 0);
      return left > 0 ? `${money(left)} es de ${payer}.` : "Todo está repartido.";
    } catch (e) { return e instanceof Error ? e.message : String(e); }
  });
</script>

<fieldset {disabled}>
  <legend>¿De quién es el gasto?</legend>
  <p class="muted meta">Lo paga {payer}: no sale de tus cuentas y nadie queda debiendo.</p>
  <div class="parts">
    <label class="field">Tu parte<input class="input num" inputmode="decimal" placeholder="0.00" bind:value={form.mine} /></label>
    {#each members.filter(m => m.id !== payerId) as member (member.id)}
      <label class="field">{member.name}<input class="input num" inputmode="decimal" placeholder="0.00"
        value={form.others[member.id] ?? ""} oninput={e => form.others[member.id] = e.currentTarget.value} /></label>
    {/each}
    {#if hasMine}
      <label class="field">Categoría de tu parte<select class="input" bind:value={form.categoryId}>
        <option value="">Sin categoría</option>
        {#each groups as g (g.id)}<optgroup label={g.name}>{#each g.categories.filter(c => !c.hidden || String(c.id) === form.categoryId) as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}</optgroup>{/each}
      </select></label>
    {/if}
  </div>
  <p class="muted meta" aria-live="polite">{summary}</p>
  {#if error}<p class="err" role="alert">{error}</p>{/if}
</fieldset>

<style>
  fieldset { min-width: 0; margin: var(--space-3) 0 0; padding: 0; border: 0; }
  legend { padding: 0; font-weight: 600; }
  .parts { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr)); gap: var(--space-3); margin: var(--space-2) 0; }
</style>
