<script lang="ts">
  // Who else pays a payment, a goal or a debt of mine, and how much.
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { refresh } from "../lib/app.svelte";
  import { helpDialog } from "../lib/dialogs.svelte";
  import { money } from "../lib/format";
  import { helpText, myPart } from "../lib/help";
  import { parseCents } from "../lib/quick-parse";
  import { remember } from "../lib/undo.svelte";
  import Icon from "./Icon.svelte";

  let dialog: HTMLDialogElement;
  let members = $state<api.FamilyMember[]>([]);
  /** A member's id, or 0 for someone new. */
  let who = $state(0), newName = $state(""), amount = $state("");
  let error = $state(""), saving = $state(false);
  let of = $derived(helpDialog.item);

  $effect(() => { if (helpDialog.open) untrack(() => {
    const { help, total } = helpDialog.item!;
    who = help?.memberId ?? 0; newName = ""; error = ""; saving = false;
    amount = (Math.min(help?.amount ?? total, total) / 100).toFixed(2);
    api.familyMembers().then(m => { members = m; if (!help && m.length) who = m[0].id; }).catch(e => error = String(e));
    if (!dialog.open) dialog.showModal();
  }); });
  let cents = $derived(parseCents(amount));
  let valid = $derived(!!cents && cents > 0 && !!of && cents <= of.total);
  let name = $derived(who ? members.find(m => m.id === who)?.name ?? of?.help?.name ?? "" : newName.trim());

  async function put(next: { memberId: number; amount: number } | null, label: string) {
    const { target, help } = helpDialog.item!;
    await api.setHelp(target, next);
    remember(label, () => api.setHelp(target, help).then(refresh));
    dialog.close(); await refresh();
  }
  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (saving) return;
    if (!who && !newName.trim()) { error = "Escribe quién te ayuda, por ejemplo “Mamá”"; return; }
    if (!valid) { error = `Escribe un monto entre $0.01 y ${money(of!.total)}`; return; }
    saving = true; error = "";
    try {
      const member = who || (await api.addFamilyMember(newName.trim())).id;
      // Kept if saving fails after this, so a second try does not add the person twice.
      if (!who) { members = await api.familyMembers(); who = member; }
      await put({ memberId: member, amount: cents! }, `${of!.name}: ${helpText({ memberId: member, name, amount: cents! }, myPart(of!.total, { memberId: member, name, amount: cents! }))}`);
    } catch (err) { error = String(err); } finally { saving = false; }
  }
  async function clear() {
    saving = true; error = "";
    try { await put(null, `${of!.name}: lo que falta lo pagas tú`); } catch (err) { error = String(err); } finally { saving = false; }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="help-title" onclose={() => helpDialog.open = false}>
  {#if of}
    <form novalidate onsubmit={submit}>
      <div class="dlg-h"><div><h2 id="help-title">¿Quién lo paga?</h2><p>{of.name} · {money(of.total)}</p></div>
        <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
      <div class="dlg-b">
        <div class="two">
          <label class="field">Te ayuda<select class="input" bind:value={who}>
            {#each members as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
            <option value={0}>Otra persona…</option></select></label>
          <label class="field">Paga<input class="input num" bind:value={amount} oninput={() => error = ""} inputmode="decimal" aria-invalid={!!error && !valid || undefined} /></label>
        </div>
        {#if !who}<label class="field">Nombre<input class="input" bind:value={newName} placeholder="Mamá" /></label>{/if}
        <p class="mine"><span>A ti te toca</span><b class="num">{valid ? money(of.total - cents!) : "–"}</b></p>
        <p class="muted small">{of.target.kind === "schedule" ? "No registra dinero. En un pago que se repite cuenta para cada cobro." : of.target.kind === "account" ? "No registra dinero. Si lo deposita en esta cuenta, su parte baja sola; si te lo da a ti, vuelve aquí y quítalo." : "No registra dinero. Cuando ya haya puesto su parte, vuelve aquí y quítalo."}</p>
        {#if error}<p class="err" role="alert">{error}</p>{/if}
      </div>
      <div class="dlg-f">{#if of.help}<button class="btn ghost" type="button" style="margin-right:auto" disabled={saving} onclick={clear}>{of.target.kind === "schedule" ? "Lo pago yo" : "Ya puso su parte"}</button>{/if}
        <button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button>
        <button class="btn primary" disabled={saving}>Guardar</button></div>
    </form>
  {/if}
</dialog>

<style>
  .mine { display: flex; justify-content: space-between; align-items: baseline; margin: 0; padding-top: var(--space-3); border-top: 1px solid var(--border); }
  .mine b { font-size: var(--text-lg); }
  .small { margin: 0; font-size: var(--text-md); }
</style>
