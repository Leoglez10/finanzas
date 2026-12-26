<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { logoOf, type Mark } from "../lib/marks";
  import Icon from "./Icon.svelte";
  let { mark }: { mark: Mark } = $props();
  let logo = $derived(logoOf(app.logos, mark.name));
</script>
<!-- The user's image comes as a data: URL and is drawn with <img>, so an SVG cannot run scripts. -->
{#if logo}<img class="merchant own" src={logo} alt="" />
{:else}<span class="merchant" style:--c={mark.color} style:background={mark.tile} aria-hidden="true"><Icon name={mark.icon} /></span>{/if}

<style>
  .own { object-fit: contain; background: #fff; box-shadow: 0 0 0 1px var(--border); }
</style>
