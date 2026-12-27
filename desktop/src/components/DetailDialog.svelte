<script lang="ts">
  import { detailDialog as state, openLogo, type Detail } from "../lib/dialogs.svelte";
  import { money, moneyParts } from "../lib/format";
  import { app } from "../lib/app.svelte";
  import { logoOf } from "../lib/marks";
  import Icon from "./Icon.svelte";
  import Merchant from "./Merchant.svelte";

  let dialog: HTMLDialogElement;
  $effect(() => { if (state.open && !dialog.open) dialog.showModal(); });
  let d = $derived(state.detail);
  let parts = $derived(moneyParts(d?.cents ?? 0));
  // Closed first: what it runs may open a form.
  function act(action: Detail["actions"][number]) { dialog.close(); void action.run(); }
</script>

<dialog class="detail" bind:this={dialog} aria-labelledby="detail-title" onclose={() => state.open = false} onclick={e => { if (e.target === dialog) dialog.close(); }}>
  {#if d}
    <div class="dlg-h"><Merchant mark={d.mark} /><h2 id="detail-title">{d.name}</h2>
      <button class="btn icon ghost" type="button" aria-label="Cerrar" onclick={() => dialog.close()}><Icon name="x" /></button></div>
    <div class="dlg-b">
      <div class="lead"><p class="money" class:pos={d.signed && d.cents > 0} aria-label={money(d.cents, d.signed)}>{d.signed && d.cents > 0 ? "+" : ""}{parts.whole}<small>.{parts.decimals}</small></p>
        {#if d.chip}<span class="chip {d.chip.tone ?? ''}">{d.chip.text}</span>{/if}</div>
      <dl>{#each d.facts.filter(f => f[1]) as [name, value] (name)}<div><dt>{name}</dt><dd>{value}</dd></div>{/each}</dl>
    </div>
    <div class="dlg-f">{#if d.mark.name}<button class="btn ghost image" type="button" onclick={() => { dialog.close(); openLogo(d!.mark); }}><Icon name="upload" />{logoOf(app.logos, d.mark.name) ? "Cambiar imagen" : "Poner imagen"}</button>{/if}{#each d.actions as a (a.label)}<button class="btn" class:primary={a.primary} type="button" onclick={() => act(a)}><Icon name={a.icon} />{a.label}</button>{/each}</div>
  {/if}
</dialog>

<style>
  .detail { width: min(420px, calc(100vw - 32px)); }
  .dlg-f { flex-wrap: wrap; }
  .image { margin-right: auto; }
  h2 { min-width: 0; overflow-wrap: anywhere; }
  .lead { display: flex; align-items: center; justify-content: space-between; gap: var(--space-3); flex-wrap: wrap; }
  .money { font-size: var(--text-xl); font-weight: 600; }
  dl { margin: 0; }
  dl div { display: flex; justify-content: space-between; gap: var(--space-4); padding: var(--space-2) 0; border-top: 1px solid var(--border); }
  dt { color: var(--muted); white-space: nowrap; }
  dd { margin: 0; font-weight: 600; text-align: right; overflow-wrap: anywhere; }
  dd::first-letter { text-transform: uppercase; }
</style>
