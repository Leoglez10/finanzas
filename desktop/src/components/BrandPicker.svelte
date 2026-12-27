<script lang="ts">
  // The logos the app knows, to fill in a name with one click. The one the typed name matches is marked.
  import { BRANDS, brandOf } from "../lib/marks";
  import Merchant from "./Merchant.svelte";
  let { of, name, onpick }: { of: "sub" | "shop"; name: string; onpick: (label: string) => unknown } = $props();
  const list = $derived(BRANDS.filter(b => b[of]));
  let current = $derived(brandOf(name)?.label);
</script>

<div class="brands" role="group" aria-label={of === "sub" ? "Suscripciones conocidas" : "Comercios conocidos"}>
  {#each list as b (b.label)}
    <button type="button" title={b.label} aria-label={b.label} aria-pressed={b.label === current} onclick={() => onpick(b.label)}><Merchant mark={{ ...b.mark, name: b.label }} /></button>
  {/each}
</div>

<style>
  .brands { display: grid; grid-template-columns: repeat(auto-fill, minmax(40px, 1fr)); gap: var(--space-1); }
  button { display: grid; place-items: center; height: 40px; padding: 0; border: 1px solid transparent; border-radius: var(--r-control); background: none; cursor: pointer; }
  button:hover { background: var(--surface-2); }
  button[aria-pressed="true"] { border-color: var(--ink); }
  button:focus-visible { outline: 2px solid var(--brand); outline-offset: 1px; }
</style>
