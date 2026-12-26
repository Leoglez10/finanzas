<script lang="ts">
  // The user's own image for a merchant or subscription; it applies right away wherever that name appears.
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { app, refresh } from "../lib/app.svelte";
  import { logoDialog } from "../lib/dialogs.svelte";
  import { logoOf } from "../lib/marks";
  import Icon from "./Icon.svelte";
  import Merchant from "./Merchant.svelte";

  let dialog: HTMLDialogElement;
  let url = $state(""), error = $state(""), busy = $state(false);
  let own = $derived(!!logoOf(app.logos, logoDialog.mark?.name));
  $effect(() => { if (logoDialog.open) untrack(() => { url = ""; error = ""; busy = false; if (!dialog.open) dialog.showModal(); }); });
  async function change(run: () => Promise<unknown>) {
    error = ""; busy = true;
    try { if (await run() !== false) { await refresh(); url = ""; } } catch (e) { error = String(e); } finally { busy = false; }
  }
  function download(e: SubmitEvent) { e.preventDefault(); if (url.trim()) void change(() => api.setLogo(logoDialog.mark!.name!, url)); }
</script>

<dialog bind:this={dialog} aria-labelledby="logo-title" onclose={() => logoDialog.open = false}>
  {#if logoDialog.mark}
    <form novalidate onsubmit={download}>
      <div class="dlg-h"><Merchant mark={logoDialog.mark} /><div><h2 id="logo-title">Imagen</h2><p>{logoDialog.mark.name}</p></div>
        <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
      <div class="dlg-b">
        <label class="field">Enlace de la imagen<input class="input" type="url" bind:value={url} placeholder="https://…" autocomplete="off" aria-describedby="logo-hint" aria-invalid={!!error || undefined} /></label>
        <p class="hint" id="logo-hint" style="text-align:left">Mejor un SVG; también PNG, JPG o WebP de hasta 512 KB. Se descarga una vez y se guarda en tus datos.</p>
        {#if error}<p class="err" role="alert">{error}</p>{/if}
        <div class="alt">
          <button class="btn sm" type="button" disabled={busy} onclick={() => change(() => api.setLogo(logoDialog.mark!.name!, null))}><Icon name="upload" />Elegir archivo…</button>
          {#if own}<button class="btn sm ghost" type="button" disabled={busy} onclick={() => change(() => api.clearLogo(logoDialog.mark!.name!))}>Quitar imagen</button>{/if}
        </div>
      </div>
      <div class="dlg-f"><button class="btn" type="button" onclick={() => dialog.close()}>Listo</button><button class="btn primary" disabled={busy || !url.trim()}>{busy ? "Descargando…" : "Usar enlace"}</button></div>
    </form>
  {/if}
</dialog>

<style>
  .alt { display: flex; gap: var(--space-2); }
</style>
