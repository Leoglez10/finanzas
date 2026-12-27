<script lang="ts">
  import Calendario from "./screens/Calendario.svelte";
  import Reportes from "./screens/Reportes.svelte";
  import Suscripciones from "./screens/Suscripciones.svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { onMount } from "svelte";
  import * as api from "./lib/api";
  import { app, refresh, start } from "./lib/app.svelte";
  import { COMMANDS, runCommand } from "./lib/commands.svelte";
  import { comboOf, isMac } from "./lib/keys";
  import { currentPref } from "./lib/views.svelte";
  import { openEntry, openImport } from "./lib/dialogs.svelte";
  import ImportDialog from "./components/ImportDialog.svelte";
  import AccountDialog from "./components/AccountDialog.svelte";
  import Icon from "./components/Icon.svelte";
  import { remember, toast, undo } from "./lib/undo.svelte";
  import { askPayments, rememberPosted } from "./lib/payments.svelte";
  import PaymentDialog from "./components/PaymentDialog.svelte";
  import Palette from "./components/Palette.svelte";
  import QuickCapture from "./screens/QuickCapture.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import DetailDialog from "./components/DetailDialog.svelte";
  import EntryDialog from "./components/EntryDialog.svelte";
  import Toast from "./components/Toast.svelte";
  import Resumen from "./screens/Resumen.svelte";
  import Familia from "./screens/Familia.svelte";
  import Tarjetas from "./screens/Tarjetas.svelte";
  import Movimientos from "./screens/Movimientos.svelte";
  import Presupuesto from "./screens/Presupuesto.svelte";
  import Proximos from "./screens/Proximos.svelte";
  import Deseos from "./screens/Deseos.svelte";
  import WishDialog from "./components/WishDialog.svelte";
  import ScheduleDialog from "./components/ScheduleDialog.svelte";
  import Ajustes from "./screens/Ajustes.svelte";
  import Deudas from "./screens/Deudas.svelte";
  import Apartados from "./screens/Apartados.svelte";
  import CardDialog from "./components/CardDialog.svelte";
  import AccountStyleDialog from "./components/AccountStyleDialog.svelte";
  import AgentNotice from "./components/AgentNotice.svelte";
  import LogoDialog from "./components/LogoDialog.svelte";
  import WidgetDialog from "./components/WidgetDialog.svelte";
  import InstallmentDialog from "./components/InstallmentDialog.svelte";
  import HelpDialog from "./components/HelpDialog.svelte";

  // The quick-capture window loads this same page at #quick and shows only that.
  const quickWindow = location.hash === "#quick";
  let dropping = $state(false);
  // Dev builds only: lets desktop/qa scripts open dialogs with the app's own state.
  if (import.meta.env.DEV) Object.assign(window, { __finanzas: { openImport, runCommand, askPayments } });
  onMount(() => {
    if (quickWindow) return;
    start().then(() => askPayments()).catch(e => app.error = String(e));
    const back = () => void askPayments();
    addEventListener("focus", back);
    const offs = [
      // From a payment notification: its button already recorded it, or it needs an answer here.
      listen<api.Posted>("payment-posted", e => { rememberPosted(e.payload); void refresh(); }),
      listen("ask-payments", () => void askPayments(true)),
      // Skips a menu event the keydown below already ran, in case both fire.
      listen<string>("menu", e => { if (e.payload !== lastKey.id || Date.now() - lastKey.at > 500) runCommand(e.payload); }),
      listen<{ id: number; label: string }>("quick-saved", e => { remember(e.payload.label, () => api.deleteEntry(e.payload.id).then(refresh)); void refresh(); }),
      listen<{ kind: "gasto" | "ingreso"; cents: number | null; payee: string; categoryId: number | null; accountId: number | null; date: string }>("quick-details", e => {
        const d = e.payload; openEntry(d.kind, null, { cents: d.cents, payee: d.payee, categoryId: d.categoryId, accountId: d.accountId, date: new Date(d.date) });
      }),
      // Tauri delivers dropped files with their paths; Rust reads them (CSV or spreadsheets, up to 5 MB).
      getCurrentWebview().onDragDropEvent(e => {
        if (e.payload.type === "enter" || e.payload.type === "over") dropping = true;
        else if (e.payload.type === "leave") dropping = false;
        else if (e.payload.type === "drop") {
          dropping = false;
          const path = e.payload.paths[0];
          if (path) api.readCsv(path).then(f => { document.querySelector<HTMLDialogElement>("dialog[open]")?.close(); openImport(f); }).catch(err => toast(String(err)));
        }
      }),
    ];
    return () => { removeEventListener("focus", back); offs.forEach(off => void off.then(f => f())); };
  });
  let screen = $derived(app.route.split(/[/?]/)[0]);
  let pref = $derived(currentPref());

  // Menu accelerators do not reach Windows and Linux while the webview has focus, so Ctrl
  // shortcuts run from here there; on Mac the native menu owns them.
  let lastKey = { id: "", at: 0 };
  function keydown(e: KeyboardEvent) {
    const combo = isMac ? null : comboOf(e);
    const command = combo && combo !== "⌘Z" ? COMMANDS.find(c => c.keys === combo) : undefined;
    if (command) { e.preventDefault(); lastKey = { id: command.id, at: Date.now() }; runCommand(command.id); return; }
    const typing = e.target instanceof Element && e.target.matches("input, textarea, select");
    if ((e.metaKey || e.ctrlKey) && !e.shiftKey && e.key.toLowerCase() === "z" && !typing && !document.querySelector("dialog[open]")) {
      e.preventDefault(); void undo();
    }
  }
</script>

<svelte:window onkeydown={keydown} />

{#if quickWindow}
  <QuickCapture />
{:else if app.error}
  <main class="main" style="display:grid;place-items:center;height:100vh">
    <article class="card" style="max-width:520px"><h2>No se pudo abrir la base de datos</h2><p class="muted" style="margin-top:8px">{app.error}</p></article>
  </main>
{:else}
  <div class="app">
    <Sidebar />
    <main class="main" id="main" tabindex="-1">
      <div class="page" data-view={pref?.view} data-size={pref?.size} data-compact={pref?.compact || undefined}>
        {#if !app.version}
          <p class="muted">Cargando…</p>
        {:else if screen === "resumen"}
          <Resumen />
        {:else if screen === "deseos"}
          <Deseos />
        {:else if screen === "deudas" && app.settings?.debts_page}
          <Deudas />
        {:else if screen === "proximos"}
          <Proximos />
        {:else if screen === "suscripciones"}
          <Suscripciones />
        {:else if screen === "reportes"}
          <Reportes />
        {:else if screen === "calendario"}
          <Calendario />
        {:else if screen === "familia"}
          {#key app.profiles.active}<Familia />{/key}
        {:else if screen === "apartados"}
          <Apartados />
        {:else if screen === "tarjetas"}
          {#key app.profiles.active}<Tarjetas />{/key}
        {:else if screen === "presupuesto"}
          <Presupuesto />
        {:else if screen === "movimientos"}
          <Movimientos />
        {:else if screen.startsWith("cuenta-")}
          {#key screen}<Movimientos accountId={Number(screen.slice(7))} />{/key}
        {:else if screen === "ajustes"}
          <Ajustes />
        {:else}
          <Resumen />
        {/if}
      </div>
    </main>
  </div>
  <DetailDialog />
  <EntryDialog />
  <ScheduleDialog />
  <PaymentDialog />
  <WishDialog />
  <Palette />
  <ImportDialog />
  <AccountDialog />
  <CardDialog />
  <AccountStyleDialog />
  <LogoDialog />
  <WidgetDialog />
  <InstallmentDialog />
  <HelpDialog />
  {#if dropping}<div class="drop"><div><Icon name="upload" />Suelta tu CSV, Excel o PDF para importarlo<small style="font-weight:400;font-size: var(--text-md);opacity:.85">Verás una vista previa antes de guardar</small></div></div>{/if}
  <AgentNotice />
  <Toast />
{/if}
