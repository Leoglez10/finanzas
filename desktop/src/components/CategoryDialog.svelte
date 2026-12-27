<script lang="ts">
  // Create, rename or hide a category, or rename a group. Hiding keeps the movements it already has.
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { refresh } from "../lib/app.svelte";
  import { remember } from "../lib/undo.svelte";
  import Icon from "./Icon.svelte";

  export type Target = { kind: "new" } | { kind: "category" | "group"; id: number; name: string };
  let { target, groups, onclose }: { target: Target; groups: { id: number; name: string }[]; onclose: () => void } = $props();

  let dialog: HTMLDialogElement;
  let name = $state(untrack(() => target.kind === "new" ? "" : target.name));
  // 0 is a group that does not exist yet.
  let groupId = $state(untrack(() => groups[0]?.id ?? 0)), groupName = $state("");
  let error = $state(""), busy = $state(false);
  $effect(() => dialog.showModal());

  async function run(work: () => Promise<unknown>) {
    if (busy) return;
    busy = true; error = "";
    try { await work(); dialog.close(); await refresh(); } catch (e) { error = String(e); } finally { busy = false; }
  }
  function save(e: SubmitEvent) {
    e.preventDefault();
    const text = name.trim(), t = target;
    if (!text) { error = "Ponle un nombre"; return; }
    if (t.kind === "new") {
      const group = groupName.trim();
      if (!groupId && !group) { error = "Ponle un nombre al grupo"; return; }
      void run(async () => {
        if (!groupId) {
          const before = new Set((await api.categoriesGrouped()).map(g => g.id));
          await api.createGroup(group);
          groupId = (await api.categoriesGrouped()).find(g => !before.has(g.id))!.id;
        }
        const id = await api.createCategory(groupId, text);
        remember(`Creaste “${text}”`, () => api.changeCategory(id, null, true).then(refresh));
      });
    } else {
      const rename = (to: string) => t.kind === "group" ? api.renameGroup(t.id, to) : api.changeCategory(t.id, to, null);
      void run(async () => { await rename(text); remember(`Ahora se llama “${text}”`, () => rename(t.name).then(refresh)); });
    }
  }
  function hide() {
    const t = target;
    if (t.kind !== "category") return;
    void run(async () => { await api.changeCategory(t.id, null, true); remember(`Ocultaste “${t.name}”`, () => api.changeCategory(t.id, null, false).then(refresh)); });
  }
</script>

<dialog bind:this={dialog} aria-labelledby="category-title" {onclose}>
  <form novalidate onsubmit={save}>
    <div class="dlg-h"><h2 id="category-title">{target.kind === "new" ? "Nueva categoría" : target.kind === "group" ? "Editar grupo" : "Editar categoría"}</h2>
      <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
    <div class="dlg-b">
      <!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
      <label class="field">Nombre<input class="input" bind:value={name} maxlength="80" autofocus /></label>
      {#if target.kind === "new"}
        <label class="field">Grupo<select class="input" bind:value={groupId}>{#each groups as g (g.id)}<option value={g.id}>{g.name}</option>{/each}<option value={0}>Grupo nuevo…</option></select></label>
        {#if !groupId}<label class="field">Nombre del grupo<input class="input" bind:value={groupName} maxlength="80" /></label>{/if}
      {:else if target.kind === "category"}<p class="muted">Si la ocultas, sus movimientos se conservan y puedes volver a mostrarla.</p>{/if}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    <div class="dlg-f">{#if target.kind === "category"}<button class="btn ghost del" type="button" disabled={busy} onclick={hide}><Icon name="archive" />Ocultar</button>{/if}
      <button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button>
      <button class="btn primary" disabled={busy}>{target.kind === "new" ? "Crear" : "Guardar"}</button></div>
  </form>
</dialog>
