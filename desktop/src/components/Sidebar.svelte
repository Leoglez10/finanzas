<script lang="ts">
  import { cardLabel } from "../lib/card-number";
  import Icon from "./Icon.svelte";
  import AccountBadge from "./AccountBadge.svelte";
  import { app, go, profileColor } from "../lib/app.svelte";
  import { money } from "../lib/format";
  import { keyLabel } from "../lib/keys";
  import { openPalette, sidebar, toggleSidebar } from "../lib/commands.svelte";
  import { openAccount, openAccountEdit, openAccountStyle, openCard, openCardAccount, openEntry, openSchedule, openTypedAccount, openWish } from "../lib/dialogs.svelte";
  import { showMenu } from "../lib/contextmenu";
  import { installUpdate, restart, updates } from "../lib/updates.svelte";

  const current = (id: string) => app.route === id || app.route.startsWith(id + "/") || app.route.startsWith(id + "?");
  // Cajitas live in Apartados, under the account that holds them.
  let open = $derived(app.accounts.filter(a => !a.closed && a.pocketOf === null));
  let closed = $derived(app.accounts.filter(a => a.closed && a.pocketOf === null));
  // Grouped by what you are doing: the day, the future, your own things. "" is the untitled first group.
  const MENU: [string, [string, string, string][]][] = [
    ["", [["resumen", "Resumen", "home"]]],
    ["Día a día", [["movimientos", "Movimientos", "list"], ["presupuesto", "Presupuesto", "pie"], ["proximos", "Próximos pagos", "clock"], ["suscripciones", "Suscripciones", "repeat"], ["calendario", "Calendario", "cal"]]],
    ["Planear", [["deseos", "Deseos", "gift"], ["deudas", "Deudas", "alert"], ["reportes", "Reportes", "chart"]]],
    ["Lo mío", [["tarjetas", "Tarjetas", "card"], ["apartados", "Apartados", "piggy"], ["familia", "Familia", "users"]]],
  ];
  let menu = $derived(MENU.map(([title, items]) => [title, items.filter(([id]) => id !== "deudas" || app.settings?.debts_page)] as const));
  const addMenu = (e: MouseEvent) => showMenu(e, [
    ["Gasto", () => openEntry("gasto")], ["Ingreso", () => openEntry("ingreso")], ["Transferencia", () => openEntry("transferencia")], null,
    ["Pago programado o suscripción", () => openSchedule()], ["Deseo o meta", () => openWish()], null,
    ["Cuenta", openAccount], ["Tarjeta de crédito", openCardAccount], ["Préstamo", () => openTypedAccount("loan")], ["Inversión", () => openTypedAccount("investment")],
  ]);
  let index = $derived(Math.max(0, app.profiles.list.findIndex(p => p.slug === app.profiles.active)));
  let active = $derived(app.profiles.list[index]);
  const narrowQuery = matchMedia("(width < 760px)");
  let narrow = $state(narrowQuery.matches);
  $effect(() => {
    const update = () => narrow = narrowQuery.matches;
    narrowQuery.addEventListener("change", update);
    return () => narrowQuery.removeEventListener("change", update);
  });
  let collapsed = $derived(sidebar.collapsed || narrow);
  // Collapsed rows keep their text for screen readers and show it as a tooltip.
  const tip = (text: string) => collapsed ? text : undefined;
  let profile = $derived({ name: active?.label ?? "Personal", color: active ? profileColor(active, index) : "var(--violet)" });
</script>

<nav class="sidebar" class:collapsed aria-label="Navegación principal">
  <div class="brand" data-tauri-drag-region><div class="brand-text"><b>Finanzas</b></div>
    {#if !narrow}<button class="side-toggle" type="button" onclick={toggleSidebar} aria-expanded={!collapsed}
      title="{collapsed ? 'Mostrar' : 'Ocultar'} la barra lateral ({keyLabel('⌘S')})" aria-label="{collapsed ? 'Mostrar' : 'Ocultar'} la barra lateral"><Icon name="sidebar" /></button>{/if}
  </div>
  <button class="cmdk" type="button" title={tip("Buscar o ejecutar")} onclick={() => openPalette()}><Icon name="search" /><span>Buscar o ejecutar…</span><kbd>{keyLabel("⌘K")}</kbd></button>
  <button class="btn primary add-any" type="button" title={tip("Agregar")} aria-haspopup="menu" onclick={addMenu}><Icon name="plus" /><span>Agregar</span></button>
  {#each menu as [title, items] (title)}
    {#if title && items.length}<div class="section">{title}</div>{/if}
    {#each items as [id, label, icon] (id)}
      <button class="nav" title={tip(label)} aria-current={current(id) ? "page" : undefined} onclick={() => go(id)}>
        <Icon name={icon} /><span>{label}</span>
        {#if id === "proximos" && app.overdue}<span class="count" aria-label="{app.overdue} vencidos">{app.overdue}</span>{/if}
      </button>
    {/each}
  {/each}
  <div class="section">Cuentas</div>
  {#each open as a (a.id)}
    <button class="nav" title={tip(cardLabel(a.name, a.lastFour))} aria-current={current(`cuenta-${a.id}`) ? "page" : undefined} onclick={() => go(`cuenta-${a.id}`)}
      oncontextmenu={e => { const card = app.cards.find(c => c.accountId === a.id); showMenu(e, [["Abrir", () => go(`cuenta-${a.id}`)], ["Editar cuenta…", () => openAccountEdit(a.id)], ["Apariencia…", () => openAccountStyle(a.id)], ...(card ? [["Datos de la tarjeta…", () => openCard(card)] as [string, () => void]] : [])]); }}>
      <AccountBadge account={a} size={22} /><span class="account-label">{a.name}{#if a.lastFour}<small>•••• {a.lastFour}</small>{/if}</span><span class="bal num" class:neg={a.balance < 0}>{money(a.balance)}</span>
    </button>
  {/each}
  <button class="nav add" type="button" title={tip("Nueva cuenta")} onclick={openAccount}><Icon name="plus" /><span>Nueva cuenta</span></button>
  {#if closed.length}
    <div class="section">Cerradas</div>
    {#each closed as a (a.id)}
      <button class="nav" title={tip(cardLabel(a.name, a.lastFour))} aria-current={current(`cuenta-${a.id}`) ? "page" : undefined} onclick={() => go(`cuenta-${a.id}`)} oncontextmenu={e => showMenu(e, [["Editar cuenta…", () => openAccountEdit(a.id)]])}><AccountBadge account={a} size={22} /><span class="account-label">{a.name}{#if a.lastFour}<small>•••• {a.lastFour}</small>{/if}</span><span class="bal num">{money(a.balance)}</span></button>
    {/each}
  {/if}
  <div class="spacer"></div>
  {#if collapsed && (updates.status === "available" || updates.status === "ready")}
    <button class="nav upd" type="button" title={updates.status === "ready" ? "Reiniciar Finanzas para usar la actualización" : `Instalar Finanzas ${updates.version}`}
      onclick={updates.status === "ready" ? restart : installUpdate}><Icon name="down" /><span>{updates.status === "ready" ? "Reiniciar Finanzas" : "Instalar actualización"}</span></button>
  {:else if !collapsed && (updates.status === "available" || updates.status === "downloading" || updates.status === "ready")}
    <div class="update" role="status">
      {#if updates.status === "available"}
        <b><Icon name="down" />Finanzas {updates.version}</b><span class="muted">Hay una versión nueva.</span>
        <button class="btn sm" onclick={installUpdate}>Instalar actualización</button>
      {:else if updates.status === "downloading"}
        <b>Descargando {updates.version}…</b><div class="bar"><span style="width:{Math.round(updates.progress * 100)}%;animation:none"></span></div>
      {:else}
        <b><Icon name="check" />Lista para usarse</b><button class="btn sm" onclick={restart}>Reiniciar Finanzas</button>
      {/if}
    </div>
  {/if}
  <div class="side-foot">
    <button class="nav" title={tip("Ajustes")} aria-current={current("ajustes") ? "page" : undefined} onclick={() => go("ajustes")}><Icon name="gear" /><span>Ajustes</span></button>
    <button class="avatar" style="--c:{profile.color}" title="Perfil: {profile.name}" aria-label="Perfil {profile.name}, abrir ajustes del perfil" onclick={() => go("ajustes/perfil")}>{profile.name[0]}</button>
  </div>
</nav>

<style>
  .add-any { justify-content: center; flex: none; margin-block: var(--space-2) var(--space-1); }
  .collapsed .add-any span { display: none; }
  .account-label small { display: block; color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
