<script lang="ts">
  // The "Vista" button of a tab: layout, tile size, density and which sections show.
  import { TABS, type Size } from "../lib/views";
  import { currentPref, currentTab, resetPref, setPref } from "../lib/views.svelte";
  import Icon from "./Icon.svelte";

  let button = $state<HTMLButtonElement>(), pop = $state<HTMLDivElement>();
  let def = $derived(TABS[currentTab()]);
  let pref = $derived(currentPref());
  let view = $derived(def?.views.find(v => v.id === pref?.view));
  let changed = $derived(!!pref && !!def && (pref.view !== def.views[0].id || pref.size !== "m" || pref.compact || pref.hidden.length > 0));
  const SIZES: [Size, string][] = [["s", "Chicos"], ["m", "Medianos"], ["l", "Grandes"]];

  function toggled(e: ToggleEvent) {
    if (e.newState !== "open" || !button || !pop) return;
    const r = button.getBoundingClientRect();
    pop.style.top = `${r.bottom + 6}px`;
    pop.style.maxHeight = `${innerHeight - r.bottom - 14}px`;
    pop.style.left = `${Math.max(8, Math.min(r.right - pop.offsetWidth, innerWidth - pop.offsetWidth - 8))}px`;
  }
  const toggleSection = (id: string) => setPref({ hidden: pref!.hidden.includes(id) ? pref!.hidden.filter(x => x !== id) : [...pref!.hidden, id] });
</script>

<!-- A fixed popover would stay behind when the window changes size. -->
<svelte:window onresize={() => { if (pop?.matches(":popover-open")) pop.hidePopover(); }} />

{#if def && pref && view}
  <button bind:this={button} type="button" class="btn view-btn" popovertarget="view-pop" aria-haspopup="dialog" aria-label="Vista: {view.label}" title="Cambiar la vista"><Icon name={view.icon} />Vista</button>
  <div bind:this={pop} id="view-pop" popover="auto" class="view-pop" role="dialog" aria-label="Vista de esta pestaña" ontoggle={toggled}>
    <fieldset class="layouts">
      <legend>Vista</legend>
      {#each def.views as v (v.id)}
        <label><input type="radio" name="tab-view" value={v.id} checked={pref.view === v.id} onchange={() => setPref({ view: v.id })} /><Icon name={v.icon} />{v.label}</label>
      {/each}
    </fieldset>
    {#if view.tiles}
      <div class="line"><span>Cuadros</span>
        <div class="seg" role="group" aria-label="Tamaño de los cuadros">{#each SIZES as [id, label] (id)}<button type="button" aria-pressed={pref.size === id} onclick={() => setPref({ size: id })}>{label}</button>{/each}</div></div>
    {/if}
    <label class="line"><span>Compacta</span><input class="switch" type="checkbox" checked={pref.compact} onchange={e => setPref({ compact: e.currentTarget.checked })} /></label>
    {#if def.sections.length}
      <fieldset class="sections">
        <legend>Mostrar</legend>
        {#each def.sections as [id, label] (id)}
          <label><input type="checkbox" checked={!pref.hidden.includes(id)} onchange={() => toggleSection(id)} />{label}</label>
        {/each}
      </fieldset>
    {/if}
    {#if changed}<button type="button" class="btn sm ghost" onclick={resetPref}><Icon name="undo" />Volver a la original</button>{/if}
  </div>
{/if}

<style>
  .view-pop { position: fixed; width: 320px; max-width: calc(100vw - 16px); overflow-y: auto; padding: var(--space-3); gap: var(--space-3); }
  .view-pop:popover-open { display: grid; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { padding: 0; margin-bottom: var(--space-2); font-size: var(--text-sm); font-weight: 650; color: var(--muted); }
  .layouts { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-2); }
  .layouts label { position: relative; display: grid; justify-items: center; align-content: start; gap: var(--space-1); padding: var(--space-3) var(--space-1) var(--space-2); border: 1px solid var(--border); border-radius: var(--r-control); font-size: var(--text-sm); font-weight: 550; text-align: center; color: var(--muted); cursor: pointer; }
  .layouts label :global(svg.i) { width: 28px; height: 28px; stroke-width: 1.4; }
  .layouts label:hover { background: var(--surface-2); color: var(--ink); }
  .layouts label:has(:checked) { border-color: var(--brand); background: var(--brand-soft); color: var(--brand); }
  .layouts label:has(:focus-visible) { outline: 2px solid var(--brand); outline-offset: 2px; }
  .layouts input { position: absolute; opacity: 0; pointer-events: none; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); font-size: var(--text-md); }
  label.line { cursor: pointer; }
  .seg button { padding: var(--space-1) var(--space-2); }
  .sections { display: grid; gap: var(--space-2); }
  .sections label { display: flex; align-items: center; gap: var(--space-2); font-size: var(--text-md); cursor: pointer; }
  .sections input { margin: 0; }
  .btn.sm { justify-self: start; }
</style>
