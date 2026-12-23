<script lang="ts">
  // The list of categories in a popover under whatever opened it. "+" on a group adds a category there and picks it.
  import { tick } from "svelte";
  import * as api from "../lib/api";
  import { categoryColor } from "../lib/format";
  import { norm } from "../lib/quick-parse";
  import Icon from "./Icon.svelte";

  let { groups }: { groups: api.CategoryGroup[] } = $props();

  let pop: HTMLDivElement;
  let value = $state<number | null>(null);
  let pick: (id: number | null) => unknown = () => {};
  /// Group getting a new category; 0 is "no groups yet", which creates one first.
  let adding = $state<number | null>(null);
  let name = $state(""), error = $state(""), busy = $state(false);

  export async function open(anchor: HTMLElement, current: number | null, onpick: (id: number | null) => unknown) {
    value = current; pick = onpick; adding = null; error = "";
    await tick();
    pop.showPopover();
    const r = anchor.getBoundingClientRect();
    const below = r.bottom + 4 + pop.offsetHeight < innerHeight - 8;
    pop.style.top = `${below ? r.bottom + 4 : Math.max(8, Math.min(r.top - 4 - pop.offsetHeight, innerHeight - pop.offsetHeight - 8))}px`;
    pop.style.left = `${Math.max(8, Math.min(r.left, innerWidth - pop.offsetWidth - 8))}px`;
    (pop.querySelector<HTMLElement>("[aria-pressed=true]") ?? pop.querySelector<HTMLElement>(".opt"))?.focus();
  }
  function choose(id: number | null) {
    pop.hidePopover();
    if (id !== value) void pick(id);
  }
  async function startAdd(group: number) {
    adding = group; name = ""; error = "";
    await tick();
    pop.querySelector<HTMLInputElement>("input")?.focus();
  }
  async function create(e: SubmitEvent) {
    e.preventDefault();
    const text = name.trim();
    if (!text || adding === null || busy) return;
    const same = groups.find(g => g.id === adding)?.categories.find(c => !c.hidden && norm(c.name) === norm(text));
    if (same) return choose(same.id);
    busy = true; error = "";
    try {
      let group = adding;
      if (!group) { await api.createGroup("General"); group = (await api.categoriesGrouped()).find(g => !g.isIncome)!.id; adding = group; }
      choose(await api.createCategory(group, text));
    } catch (e) { error = String(e); } finally { busy = false; }
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape" && adding !== null) { e.preventDefault(); e.stopPropagation(); adding = null; pop.querySelector<HTMLElement>(".opt")?.focus(); return; }
    if (e.target instanceof HTMLInputElement) return;
    const options = [...pop.querySelectorAll<HTMLElement>(".opt")];
    const at = options.indexOf(document.activeElement as HTMLElement);
    const to = e.key === "ArrowDown" ? (at + 1) % options.length : e.key === "ArrowUp" ? (at <= 0 ? options.length : at) - 1
      : e.key === "Home" ? 0 : e.key === "End" ? options.length - 1 : -1;
    if (to >= 0) { e.preventDefault(); options[to].focus(); }
  }
</script>

{#snippet option(id: number | null, text: string)}
  <button type="button" class="opt" aria-pressed={id === value} onclick={() => choose(id)}>
    <span class="dot" style="background:{categoryColor(id)}"></span><span class="name">{text}</span>{#if id === value}<Icon name="check" />{/if}
  </button>
{/snippet}
{#snippet form(label: string)}
  <form class="new" onsubmit={create}>
    <input class="input" bind:value={name} placeholder="Nueva categoría" aria-label={label} disabled={busy} />
    <button class="btn icon sm primary" aria-label="Crear categoría" disabled={busy || !name.trim()}><Icon name="check" /></button>
  </form>
  {#if error}<p class="neg err" role="alert">{error}</p>{/if}
{/snippet}

<div bind:this={pop} popover="auto" class="cat-pop" role="dialog" aria-label="Elegir categoría" tabindex="-1" onkeydown={keys}>
  {@render option(null, "Sin categoría")}
  {#each groups as g (g.id)}
    <div class="group"><span>{g.name}</span>
      <button type="button" class="btn icon sm ghost" title="Nueva categoría en {g.name}" aria-label="Nueva categoría en {g.name}" onclick={() => startAdd(g.id)}><Icon name="plus" /></button>
    </div>
    {#each g.categories.filter(c => !c.hidden || c.id === value) as c (c.id)}{@render option(c.id, c.name)}{/each}
    {#if adding === g.id}{@render form(`Nueva categoría en ${g.name}`)}{/if}
  {:else}
    {#if adding === null}<button type="button" class="opt" onclick={() => startAdd(0)}><Icon name="plus" />Nueva categoría</button>
    {:else}{@render form("Nueva categoría")}{/if}
  {/each}
</div>

<style>
  .cat-pop { position: fixed; width: 264px; max-height: min(460px, calc(100vh - 16px)); overflow-y: auto; overscroll-behavior: contain; }
  .cat-pop:popover-open { animation: pop .14s ease-out; }
  .opt { display: flex; align-items: center; gap: var(--space-2); width: 100%; min-height: 32px; padding: 4px var(--space-2); border: 0; border-radius: var(--r-control); background: none; color: inherit; font: inherit; font-size: var(--text-md); text-align: left; cursor: pointer; }
  .opt:hover, .opt:focus-visible { background: var(--brand-soft); outline: none; }
  .opt[aria-pressed="true"] { font-weight: 600; }
  .opt :global(svg) { color: var(--brand); flex: none; }
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex: none; }
  .group { display: flex; align-items: center; justify-content: space-between; margin-top: var(--space-1); padding-left: var(--space-2); border-top: 1px solid var(--border); padding-top: var(--space-1); font-size: var(--text-sm); font-weight: 650; color: var(--muted); }
  .new { display: flex; align-items: center; gap: var(--space-1); padding: var(--space-1); }
  .new .input { min-height: 32px; padding: 0 var(--space-2); }
  .err { margin: 0; padding: 0 var(--space-2) var(--space-1); font-size: var(--text-sm); }
  @media (prefers-reduced-motion: reduce) { .cat-pop:popover-open { animation: none; } }
</style>
