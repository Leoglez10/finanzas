<script lang="ts">
  import * as api from "../lib/api";
  import { entryMark, opens, showEntry, showUpcoming } from "../lib/details";
  import { app, go, updateSettings } from "../lib/app.svelte";
  import { openAccount, openEntry, openSchedule, openWidget, openWish } from "../lib/dialogs.svelte";
  import { money, monthKey, monthTitle, monthShort, shiftMonth, change, categoryColor, parseDay, daysBetween, dayNumber, dayMonth, monthDate, isoDay, monthSpan } from "../lib/format";
  import { helpText, myPart } from "../lib/help";
  import Icon from "../components/Icon.svelte";
  import Merchant from "../components/Merchant.svelte";
  import AccountBadge from "../components/AccountBadge.svelte";
  import Kpi from "../components/Kpi.svelte";
  import Money from "../components/Money.svelte";
  import MonthPicker from "../components/MonthPicker.svelte";
  import { NARROW, SIZE_NAMES, WIDE, merge, move, narrowed, readLayout, takeOver, reading, resize, settle, step, toggle, widgetDef, type Layout, type Slot } from "../lib/dashboard";
  import { ownDef } from "../lib/widgets";
  import WidgetView from "../components/WidgetView.svelte";
  import { tick, untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { slide as grow } from "svelte/transition";
  import { kindOf, planText } from "../lib/goals";
  import { debtCandidates } from "../lib/debts";
  import Topbar from "../components/Topbar.svelte";

  let month = $state(monthKey(app.today));
  let range = $state(6);
  // The shown period runs from `fromMonth` to `month` (both YYYYMM, inclusive).
  let fromMonth = $state(monthKey(app.today));
  const monthsBetween = (a: number, b: number) => (Math.floor(b / 100) - Math.floor(a / 100)) * 12 + (b % 100) - (a % 100) + 1;
  let span = $derived(Math.max(1, monthsBetween(fromMonth, month)));
  let start = $derived(fromMonth);
  // The arrows move the whole period: three months back from a quarter, one from a month.
  const shift = (dir: number) => { month = shiftMonth(month, dir * span); fromMonth = shiftMonth(fromMonth, dir * span); };
  // Movimientos opens on the same months the summary shows.
  let periodQuery = $derived(span === 1 ? `mes=${month}` : `desde=${isoDay(monthDate(start))}&hasta=${isoDay(new Date(Math.floor(month / 100), month % 100, 0))}`);
  let title = $derived(monthSpan(start, month));
  let against = $derived(span === 1 ? undefined : `los ${span} meses anteriores`);
  let data = $state<{ overview: api.Overview; upcoming: api.UpcomingItem[]; wishes: api.WishView[]; reserved: number; debts: api.DebtsView } | null>(null);
  let error = $state("");

  // Widget layout: cell, size and visibility, saved in the profile's database. "Personalizar" lets you drag, resize, hide and add widgets.
  let editing = $state(false);
  let layout = $state.raw<Layout>(readLayout(null));
  /** Widgets made by the user or an agent; null until the arrangement is read. */
  let own = $state.raw<api.WidgetView[] | null>(null);
  let defs = $derived((own ?? []).map(v => ownDef(v.id, v.spec)));
  const defOf = (id: string) => defs.find(d => d.id === id) ?? widgetDef(id);
  // Saves go one after another, and an arrangement read before the latest one is dropped.
  let saving = Promise.resolve(true), saves = 0, owner = "";
  const save = (next: Layout) => {
    const profile = owner;
    layout = next; saves++;
    saving = saving.then(() => api.saveDashboardLayout(JSON.stringify(next), profile)).catch(e => { error = String(e); return false; });
  };
  $effect(() => {
    void app.version; void app.profiles.active;
    // Never under a widget being dragged: it is read again when it lands.
    if (active) return;
    const first = isoDay(monthDate(start)), end = isoDay(new Date(Math.floor(month / 100), month % 100, 0));
    let live = true, asked = 0;
    void saving.then(() => { asked = saves; return api.dashboard(first, end); }).then(d => {
      if (!live) return;
      own = d.widgets; owner = d.profile;
      if (asked !== saves) return;
      // Up to 0.19 it lived in this window's storage: take it over once.
      const key = `finanzas.dashboard.${d.profile}`, old = localStorage.getItem(key);
      const mine = d.widgets.map(v => ownDef(v.id, v.spec)), taken = old ? takeOver(old, d.layout, mine) : null;
      if (!taken) { layout = readLayout(d.layout, mine); return; }
      save(taken);
      void saving.then(saved => { if (saved) localStorage.removeItem(key); });    }).catch(e => { if (live) { own ??= []; error = String(e); } });
    return () => { live = false; };
  });
  // resumen?widget=12 shows that widget (the notice of what an agent did links here), once.
  let found = $state<string | null>(null);
  $effect(() => {
    const id = `w${new URLSearchParams(app.route.split("?")[1] ?? "").get("widget")}`;
    if (!data || !own?.some(v => `w${v.id}` === id)) return;
    untrack(() => { go("resumen"); found = id; void reveal(id); setTimeout(() => found = null, 1600); });
  });
  const editWidget = (id: string) => { const v = own?.find(o => `w${o.id}` === id); openWidget(v?.id ?? null, v?.spec ?? null, isoDay(monthDate(start)), isoDay(new Date(Math.floor(month / 100), month % 100, 0))); };
  let gridEl = $state<HTMLDivElement>();
  let gridWidth = $state(0);
  /** The columns follow the space the grid really has, sidebar open or not. */
  let cols = $derived(gridWidth && gridWidth < 780 ? NARROW : WIDE);
  let all = $derived(cols === WIDE ? layout.wide : layout.narrow ?? narrowed(layout.wide));
  const usable = (s: Slot) => s.id !== "deudas" || !!app.settings?.debts_page;
  let placed = $derived(settle(reading(all.filter(s => !s.hidden && usable(s)))));
  // While dragging or resizing, the arrangement being tried; it is saved on release.
  let trying = $state.raw<Slot[] | null>(null);
  // In reading order, so Tab goes through the widgets as they look.
  let shown = $derived(reading(trying ?? placed));
  let hidden = $derived(all.filter(s => s.hidden && usable(s)));
  let status = $state("");
  const commit = (next: Slot[]) => save(cols === WIDE ? { ...layout, wide: merge(all, next) } : { ...layout, narrow: merge(all, next) });
  const widgetEl = (id: string) => gridEl?.querySelector<HTMLElement>(`[data-widget="${id}"]`);
  const reveal = async (id: string) => { await tick(); widgetEl(id)?.scrollIntoView({ block: "nearest", behavior: reduceMotion ? "auto" : "smooth" }); };
  function hide(id: string) { save(toggle(layout, id)); status = `${defOf(id).title} oculto`; }
  function add(id: string) { save(toggle(layout, id)); status = `${defOf(id).title} agregado`; void reveal(id); }
  function setSize(id: string, w: number, h: number) {
    commit(resize(placed, id, w, h, cols, defOf(id).min));
    const s = placed.find(p => p.id === id)!;
    status = `${defOf(id).title}: ${s.w} de ancho, ${s.h} de alto`;
  }
  // Edit mode lists hidden widgets after the visible ones; otherwise they are not drawn.
  // People coming from an earlier version: offer the Deudas page once, only when they have something that looks like a debt.
  const DEBTS_OFFER = "finanzas.offer.deudas";
  let offerDismissed = $state(localStorage.getItem(DEBTS_OFFER) === "1");
  let debtOffer = $derived(!offerDismissed && app.settings && !app.settings.debts_page ? debtCandidates(app.accounts) : []);
  const dismissOffer = () => { localStorage.setItem(DEBTS_OFFER, "1"); offerDismissed = true; };
  async function enableDebts() { dismissOffer(); await updateSettings({ debts_page: true }); go("deudas"); }
  let active = $state<string | null>(null);
  // While dragging, a copy of the widget floats under the pointer; its place in the grid stays as a dashed gap.
  // Its position is written straight to the element once per frame, outside Svelte's reactivity.
  let ghost = $state.raw<{ id: string; x: number; y: number; w: number; h: number } | null>(null);
  let floatEl = $state<HTMLDivElement>();
  const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const SLIDE_MS = 180, ROW = 100, GAP = 16;
  /** The others slide to their new place. Only the position moves: scaling them, as `flip` does, would stretch the text. */
  const slide = (_: Element, { from, to }: { from: DOMRect; to: DOMRect }) =>
    ({ duration: reduceMotion ? 0 : SLIDE_MS, easing: cubicOut, css: (_t: number, u: number) => `transform: translate(${u * (from.left - to.left)}px, ${u * (from.top - to.top)}px)` });
  /** Grid measures now: the grid's corner on screen (it moves when the page scrolls) and the pitch of a cell. */
  const measures = () => { const r = gridEl!.getBoundingClientRect(); return { left: r.left, top: r.top, cw: (r.width + GAP) / cols, ch: ROW + GAP }; };
  const same = (a: Slot[], b: Slot[]) => a.every(s => { const o = b.find(p => p.id === s.id); return o && o.x === s.x && o.y === s.y && o.w === s.w && o.h === s.h; });
  const attempt = (next: Slot[]) => { if (!same(next, trying ?? placed)) trying = next; };

  /** Follows one pointer, a step per frame, scrolling the page near its edges. Starts after 4 px so a click does nothing. */
  function follow(e: PointerEvent, start: () => void, onFrame: (x: number, y: number) => void, onEnd: (kept: boolean) => void) {
    if (e.button !== 0 || active) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement).focus({ preventScroll: true });
    const scroller = gridEl!.closest<HTMLElement>(".main");
    let x = e.clientX, y = e.clientY, started = false, frame = 0, last = 0;
    const stop = new AbortController(), on = { signal: stop.signal };
    const loop = (now: number) => {
      const dt = Math.min(32, now - (last || now)); last = now;
      if (scroller) {
        const r = scroller.getBoundingClientRect(), EDGE = 70;
        const push = y < r.top + EDGE ? y - r.top - EDGE : y > r.bottom - EDGE ? y - r.bottom + EDGE : 0;
        if (push) scroller.scrollTop += Math.max(-1, Math.min(1, push / EDGE)) * dt * 1.1;
      }
      onFrame(x, y);
      frame = requestAnimationFrame(loop);
    };
    const end = (kept: boolean) => { stop.abort(); cancelAnimationFrame(frame); if (started) { if (kept) onFrame(x, y); onEnd(kept); } };
    addEventListener("pointermove", ev => {
      if (ev.pointerId !== e.pointerId) return;
      x = ev.clientX; y = ev.clientY;
      if (!started && Math.hypot(x - e.clientX, y - e.clientY) > 4) { started = true; start(); frame = requestAnimationFrame(loop); }
    }, on);
    addEventListener("pointerup", ev => { if (ev.pointerId === e.pointerId) end(true); }, on);
    addEventListener("pointercancel", ev => { if (ev.pointerId === e.pointerId) end(false); }, on);
    addEventListener("blur", () => end(false), on);
    addEventListener("keydown", ev => { if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); end(false); } }, { ...on, capture: true });
  }

  // Pointer-based drag (Tauri takes HTML drag-and-drop for file drops). Every step is worked out from the arrangement
  // at the start, so passing over a widget and coming back leaves it where it was.
  function startDrag(e: PointerEvent, id: string) {
    const r = widgetEl(id)!.getBoundingClientRect();
    const dx = e.clientX - r.left, dy = e.clientY - r.top, base = placed, columns = cols;
    follow(e, () => { active = id; ghost = { id, x: r.left, y: r.top, w: r.width, h: r.height }; }, (x, y) => {
      const left = x - dx, top = y - dy, m = measures();
      if (floatEl) floatEl.style.translate = `${left}px ${top}px`;
      attempt(move(base, id, Math.round((left - m.left) / m.cw), Math.round((top - m.top) / m.ch), columns));
    }, async kept => {
      const slot = (kept && trying || base).find(s => s.id === id)!;
      if (kept && trying) { commit(trying); status = `${defOf(id).title}: columna ${slot.x + 1}, fila ${slot.y + 1}`; }
      trying = null;
      const m = measures();
      if (floatEl && !reduceMotion) {
        await floatEl.animate({ translate: `${m.left + slot.x * m.cw}px ${m.top + slot.y * m.ch}px`, rotate: "0deg", scale: 1 }, { duration: SLIDE_MS, easing: "cubic-bezier(.2,.8,.2,1)", fill: "forwards" }).finished.catch(() => {});
      }
      ghost = null; active = null;
    });
  }

  // The corner changes width and height at once. The widget takes each whole size as the pointer reaches it and an
  // outline follows the pointer in between.
  function startResize(e: PointerEvent, id: string) {
    const base = placed, columns = cols, slot = base.find(s => s.id === id)!;
    const r = widgetEl(id)!.getBoundingClientRect();
    const dx = r.right - e.clientX, dy = r.bottom - e.clientY;
    const outline = document.createElement("div");
    outline.className = "size-preview";
    follow(e, () => { active = id; widgetEl(id)!.append(outline); }, (x, y) => {
      const m = measures(), now = (trying ?? base).find(s => s.id === id)!;
      const w = x + dx - m.left - slot.x * m.cw, h = y + dy - m.top - now.y * m.ch;
      attempt(resize(base, id, Math.min(columns - slot.x, Math.round((w + GAP) / m.cw)), Math.round((h + GAP) / m.ch), columns, defOf(id).min));
      const next = (trying ?? base).find(s => s.id === id)!;
      outline.style.width = `${Math.max(60, w)}px`; outline.style.height = `${Math.max(60, h)}px`;
      outline.dataset.label = `${next.w} × ${next.h}`;
    }, kept => {
      outline.remove();
      if (kept && trying) commit(trying);
      trying = null; active = null;
    });
  }

  const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
  async function onKey(e: KeyboardEvent, id: string) {
    if (e.metaKey || e.ctrlKey || e.altKey || active) return;
    if (e.key === "Delete" || e.key === "Backspace") { e.preventDefault(); hide(id); return; }
    const arrow = ARROWS[e.key];
    if (!arrow) return;
    e.preventDefault();
    const handle = e.currentTarget as HTMLElement, s = placed.find(p => p.id === id)!;
    if (e.shiftKey) setSize(id, s.w + arrow[0], s.h + arrow[1]);
    else {
      const next = step(placed, id, arrow[0], arrow[1], cols);
      if (next === placed) return;
      commit(next);
      const now = next.find(p => p.id === id)!;
      status = `${defOf(id).title}: columna ${now.x + 1}, fila ${now.y + 1}`;
    }
    // Moving the node in the page drops its focus in WebKit.
    await reveal(id);
    handle.focus({ preventScroll: true });
  }

  $effect(() => {
    void app.version; const m = month, r = range, n = span;
    Promise.all([api.overview(m, r, n), api.upcoming(), api.wishes(), api.debts()])
      .then(([overview, upcoming, wishes, debts]) => { data = { overview, upcoming, wishes, reserved: wishes.reduce((s, w) => s + w.wish.reserved, 0), debts }; error = ""; })
      .catch(e => error = String(e));
  });

  const viewOf = (u: api.UpcomingItem) => api.schedules().then(list => list.find(v => v.schedule.id === u.scheduleId));
  // A family payment has no schedule of its own here: it is edited in Familia.
  const editPayment = async (u: api.UpcomingItem) => { const view = await viewOf(u); if (view) openSchedule(view); else if (u.familyMemberId !== undefined) go(`familia?familiar=${u.familyMemberId}`); };
  const showPayment = async (u: api.UpcomingItem) => showUpcoming(u, await viewOf(u), app.today, [{ label: "Editar", icon: "edit", run: () => editPayment(u) }]);
  let o = $derived(data?.overview);
  let income = $derived(o?.current.income ?? 0);
  let spent = $derived(o?.current.expenses ?? 0);
  // Still to pay: scheduled outflows dated in the shown months.
  let pending = $derived(data ? -data.upcoming.filter(u => { const k = monthKey(parseDay(u.date)); return u.mine < 0 && k >= start && k <= month; }).reduce((s, u) => s + u.mine, 0) : 0);
  let aside = $derived(o?.setAside ?? 0);
  let free = $derived(income - spent - pending - aside);
  const pct = (n: number) => income > 0 ? Math.max(0, Math.min(100, n / income * 100)) : 0;
  let stops = $derived.by(() => {
    if (!o || !o.spendingTotal) return "var(--surface-2) 0 100%";
    let at = 0;
    return o.spending.map(c => { const from = at; at += c.spent / o.spendingTotal * 100; return `${categoryColor(c.categoryId)} ${from}% ${at}%`; }).join(",");
  });
  let maxBar = $derived(o ? Math.max(1, ...o.chart.map(p => Math.max(p.income, p.expenses))) * 1.08 : 1);
  let average = $derived(o && o.chart.length ? o.chart.reduce((s, p) => s + p.income - p.expenses, 0) / o.chart.length : 0);
</script>

<Topbar {title} sub="Resumen">
  {#snippet lead()}
    <div class="month">
      <button class="btn icon" aria-label="Periodo anterior" onclick={() => shift(-1)}><Icon name="left" /></button>
      <button class="btn icon" aria-label="Periodo siguiente" onclick={() => shift(1)}><Icon name="right" /></button>
      <MonthPicker from={fromMonth} to={month} today={app.today} onchange={(f, t) => { fromMonth = f; month = t; }} />
    </div>
  {/snippet}
  {#snippet actions()}
    <button class="btn" class:primary={editing} aria-pressed={editing} onclick={() => editing = !editing}><Icon name={editing ? "check" : "edit"} />{editing ? "Listo" : "Personalizar"}</button>
    <button class="btn" onclick={() => openEntry("ingreso")}><Icon name="plus" />Ingreso</button>
    <button class="btn primary" onclick={() => openEntry("gasto")}><Icon name="minus" />Gasto</button>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if o && data && own}
  {#if !o.firstRun.hasAccount || !o.firstRun.hasCategorizedIncome || !o.firstRun.hasBudget}
    <article class="card">
      <div class="card-h"><h2>Primeros pasos</h2></div>
      <div class="list">
        {#each [[o.firstRun.hasAccount, "Crea una cuenta", "Tu banco, efectivo o tarjeta.", "Nueva cuenta", openAccount], [o.firstRun.hasCategorizedIncome, "Registra un ingreso con categoría", "Así el presupuesto sabe cuánto puedes asignar.", "Nuevo ingreso", () => openEntry("ingreso")], [o.firstRun.hasBudget, "Asigna tu presupuesto", "Dale un destino a cada peso.", "Ir a Presupuesto", () => go("presupuesto")]] as [done, title, text, label, run] (title)}
          <div class="row">
            <span class="ic sm {done ? 'ok' : ''}"><Icon name={done ? "check" : "right"} /></span>
            <div class="grow"><p class="title" style:text-decoration={done ? "line-through" : "none"}>{title}</p><p class="meta">{text}</p></div>
            {#if !done}<button class="btn sm" onclick={run as () => void}>{label}</button>{/if}
          </div>
        {/each}
      </div>
    </article>
  {/if}
  {#if debtOffer.length}
    <article class="card offer" role="status">
      <span class="ic sm"><Icon name="card" /></span>
      <div class="grow"><p class="title">Nuevo: página Deudas</p>
        <p class="meta">Vemos {debtOffer.length === 1 ? `“${debtOffer[0].name}”` : `${debtOffer.length} cuentas`} que parece{debtOffer.length === 1 ? "" : "n"} deuda o tarjeta. Junta tus tarjetas y préstamos y te dice cuánto pagar para no generar intereses.</p></div>
      <button class="btn sm" onclick={enableDebts}>Activar</button>
      <button class="btn sm ghost" onclick={dismissOffer}>Ahora no</button>
    </article>
  {/if}
  {#if editing}
    <div class="dash-tray" role="region" aria-label="Personalizar resumen" transition:grow={{ duration: reduceMotion ? 0 : SLIDE_MS }}>
      <p class="muted" id="dash-help">Arrastra un widget para moverlo. Cambia su tamaño desde la esquina o con S, M, L y XL. Con el teclado: flechas para mover, Mayús + flechas para el tamaño y Supr para ocultar.</p>
      <button class="btn sm ghost" onclick={() => { save(readLayout(null, defs)); status = "Resumen restablecido"; }}>Restablecer</button>
      <div class="gallery" role="group" aria-label="Agregar widgets">
        <button class="btn sm primary" onclick={() => editWidget("")}><Icon name="plus" />Crear widget</button>
        {#each hidden as s (s.id)}<button class="btn sm" aria-label="Agregar {defOf(s.id).title}" onclick={() => add(s.id)}><Icon name="plus" />{defOf(s.id).title}</button>{/each}
      </div>
    </div>
  {/if}
  <p class="sr" role="status">{status}</p>
  <div class="dash" class:editing class:moving={active !== null} bind:this={gridEl} bind:clientWidth={gridWidth} style="--cols:{cols};--row:{ROW}px;--gap:{GAP}px">
    {#each shown as s (s.id)}
      {@const def = defOf(s.id)}
      <div class="w" style:grid-area="{s.y + 1} / {s.x + 1} / span {s.h} / span {s.w}" class:found={found === s.id} class:dragging={ghost?.id === s.id} class:sizing={active === s.id && !ghost} data-widget={s.id} animate:slide>
        <div class="body" inert={editing}>{@render widget(s.id)}</div>
        {#if editing}
          <button class="handle" aria-label="Mover {def.title}" aria-describedby="dash-help" onpointerdown={e => startDrag(e, s.id)} onkeydown={e => onKey(e, s.id)}></button>
          {#if s.id.startsWith("w")}<button class="btn icon sm remove change" aria-label="Editar {def.title}" title="Editar" onclick={() => editWidget(s.id)}><Icon name="edit" /></button>{/if}
          <button class="btn icon sm remove" aria-label="Ocultar {def.title}" title="Ocultar" onclick={() => hide(s.id)}><Icon name="x" /></button>
          <div class="seg sizes" role="group" aria-label="Tamaño de {def.title}">
            {#each def.sizes as [w, h], i (i)}
              <button aria-pressed={s.w === Math.min(w, cols) && s.h === h} title="{Math.min(w, cols)} × {h}" onclick={() => setSize(s.id, w, h)}>{SIZE_NAMES[i]}</button>
            {/each}
          </div>
          <span class="grip" aria-hidden="true" title="Arrastra para cambiar el tamaño" onpointerdown={e => startResize(e, s.id)}></span>
        {/if}
      </div>
    {/each}
  </div>
  {#if ghost}
    <div bind:this={floatEl} class="floating" aria-hidden="true" inert style="width:{ghost.w}px;height:{ghost.h}px;translate:{ghost.x}px {ghost.y}px"><div class="body">{@render widget(ghost.id)}</div></div>
  {/if}
{/if}

{#snippet widget(id: string)}
  {#if o && data}
    {@const mine = own?.find(v => `w${v.id}` === id)}
    {#if mine}<WidgetView spec={mine.spec} data={mine.data} error={mine.error} />
    {:else if id === "hero"}
    <article class="card hero">
      <p class="label">{free >= 0 ? "Te sobra" : "Te falta"} {span === 1 ? "este mes" : "en el periodo"}</p>
      <Money cents={free} />
      <p class="note">Después de pagar lo programado{aside > 0 ? " y apartar en cajitas" : ""} · {pct(free).toFixed(0)}% de tus ingresos</p>
      <div class="flow" role="img" aria-label="Gastado {pct(spent).toFixed(0)}%, por pagar {pct(pending).toFixed(0)}%, apartado {pct(aside).toFixed(0)}%, libre {pct(free).toFixed(0)}%">
        <span style="width:{pct(spent)}%;background:var(--expense)"></span><span style="width:{pct(pending)}%;background:var(--warn)"></span>{#if aside > 0}<span style="width:{pct(aside)}%;background:var(--violet)"></span>{/if}<span style="width:{pct(free)}%;background:var(--income)"></span>
      </div>
      <div class="legend">
        <div><p><i style="background:var(--muted)"></i>Ingresos</p><b class="num">{money(income)}</b></div>
        <div><p><i style="background:var(--expense)"></i>Gastado</p><b class="num">{money(spent)}</b></div>
        <div><p><i style="background:var(--warn)"></i>Por pagar</p><b class="num">{money(pending)}</b></div>
        {#if aside}<div><p><i style="background:var(--violet)"></i>{aside > 0 ? "Apartado" : "Sacado de cajitas"}</p><b class="num">{money(Math.abs(aside))}</b></div>{/if}
        <div><p><i style="background:var(--income)"></i>Libre</p><b class="num">{money(free)}</b></div>
      </div>
    </article>
    {:else if id === "pagos"}
    <article class="card">
      <div class="card-h"><h2>Pagos por hacer</h2><button class="link" onclick={() => go("proximos")}>Ver todos</button></div>
      <div class="list">
        {#each data.upcoming.slice(0, 12) as u (u.scheduleId + u.date)}
          {@const d = parseDay(u.date)}{@const days = daysBetween(app.today, d)}
          <div class="row" use:opens={() => showPayment(u)}>
            <div class="date" class:over={u.overdue}><b>{dayNumber(d)}</b><small>{dayMonth(d)}</small></div>
            <div class="grow"><p class="title"><button class="edit-name" title="Ver el pago" aria-haspopup="dialog">{u.name}</button></p>
              <p class="meta">{#if u.overdue}<span class="chip bad">Vencido hace {-days} d</span>{:else if days === 0}<span class="chip warn">Hoy</span>{:else}en {days} días{/if}{#if u.autoPost}{" · automático"}{/if}{#if u.help}{" · "}{helpText(u.help, -u.mine)}{/if}</p></div>
            <b class="num" class:pos={u.amount > 0} class:muted={!u.mine}>{money(u.mine || u.amount, true)}</b>
          </div>
        {:else}<p class="muted">Nada programado en los próximos 30 días.</p>{/each}
      </div>
    </article>
    {:else if id === "kpis"}
  <section class="kpis">
    <Kpi label="Saldo en cuentas" cents={o.totalBalance} onclick={() => go("movimientos")} hint="Ver movimientos" />
    <Kpi tone="ok" label="Ingresos" cents={income} note={change(o.incomeChange, shiftMonth(month, -1), against)} onclick={() => go(`movimientos?${periodQuery}&tipo=ingresos`)} hint="Ver los ingresos de este periodo" />
    <Kpi tone="bad" label="Gastos" cents={spent} note={change(o.expensesChange, shiftMonth(month, -1), against)} onclick={() => go(`movimientos?${periodQuery}&tipo=gastos`)} hint="Ver los gastos de este periodo" />
    <Kpi tone="violet" label="Apartado en deseos" cents={data.reserved} onclick={() => go("deseos")} hint="Ver deseos y metas" />
  </section>
    {:else if id === "saldo"}
      <section class="kpis single"><Kpi label="Saldo en cuentas" cents={o.totalBalance} onclick={() => go("movimientos")} hint="Ver movimientos" /></section>
    {:else if id === "ingresos"}
      <section class="kpis single"><Kpi tone="ok" label="Ingresos" cents={income} note={change(o.incomeChange, shiftMonth(month, -1), against)} onclick={() => go(`movimientos?${periodQuery}&tipo=ingresos`)} hint="Ver los ingresos de este periodo" /></section>
    {:else if id === "gastos"}
      <section class="kpis single"><Kpi tone="bad" label="Gastos" cents={spent} note={change(o.expensesChange, shiftMonth(month, -1), against)} onclick={() => go(`movimientos?${periodQuery}&tipo=gastos`)} hint="Ver los gastos de este periodo" /></section>
    {:else if id === "apartado"}
      <section class="kpis single"><Kpi tone="violet" label="Apartado en deseos" cents={data.reserved} onclick={() => go("deseos")} hint="Ver deseos y metas" /></section>
    {:else if id === "gasto"}
    <article class="card">
      <div class="card-h"><h2>¿En qué se va el dinero?</h2><button class="link" onclick={() => go(`movimientos?${periodQuery}`)}>Movimientos</button></div>
      {#if o.spending.length}
        <div class="spend">
          <div class="donut" style="background:conic-gradient({stops})" role="img" aria-label="Gasto por categoría"><div><span><b class="num">{money(o.spendingTotal)}</b><small>gastado</small></span></div></div>
          <div class="cats">
            {#each o.spending as c (c.categoryId)}
              <button class="cat" style="--c:{categoryColor(c.categoryId)}" onclick={() => go(`movimientos?${periodQuery}&categoria=${c.categoryId}`)}>
                <i></i><span>{c.name}</span><span class="muted num">{(c.spent / o.spendingTotal * 100).toFixed(0)}%</span><b class="num">{money(c.spent)}</b>
              </button>
            {/each}
          </div>
        </div>
      {:else}<p class="muted">Sin gastos con categoría {span === 1 ? "este mes" : "en el periodo"}.</p>{/if}
    </article>
    {:else if id === "chart"}
    <article class="card">
      <div class="card-h"><h2>Ingresos vs gastos</h2>
        <div class="seg range" style="margin-left:auto" role="group" aria-label="Rango">
          <button aria-pressed={range === 6} onclick={() => range = 6}>6 meses</button><button aria-pressed={range === 12} onclick={() => range = 12}>12 meses</button>
        </div>
      </div>
      <div class="chart" class:dense={o.chart.length > 6}>
        {#each o.chart as p (p.month)}
          {@const name = monthDate(p.month).toLocaleDateString("es-MX", { month: "long", year: "numeric" })}
          <button class="col" class:cur={p.month >= start && p.month <= month} onclick={() => go(`movimientos?mes=${p.month}`)} aria-label="{name}: ingresos {money(p.income)}, gastos {money(p.expenses)}. Ver movimientos">
            <span class="pair"><span style="height:{p.income / maxBar * 100}%;background:var(--income)"></span><span style="height:{p.expenses / maxBar * 100}%;background:var(--expense)"></span></span>
            <small>{monthShort(p.month)}</small>
            <span class="tip" aria-hidden="true"><b style="text-transform:capitalize">{name}</b><span>Ingresos <b>{money(p.income)}</b></span><span>Gastos <b>{money(p.expenses)}</b></span><span>Neto <b>{money(p.income - p.expenses, true)}</b></span><small style="opacity:.7">Clic para ver movimientos</small></span>
          </button>
        {/each}
      </div>
      <div class="average"><span class="muted">Ahorro promedio al mes</span><b class="num" class:pos={average >= 0} class:neg={average < 0}>{money(Math.round(average))}</b></div>
    </article>
    {:else if id === "presupuesto"}
      <article class="card">
        <div class="card-h"><h2>Presupuesto · {monthTitle(month)}</h2><button class="link" onclick={() => go("presupuesto")}>Ver todo</button></div>
        <div class="list">
          {#each o.budgetProgress as b (b.categoryId)}
            {@const share = b.budgeted > 0 ? Math.max(0, Math.min(100, b.spent / b.budgeted * 100)) : 0}
            <div class="row" style="display:grid;gap:6px">
              <div style="display:flex;justify-content:space-between;gap:8px"><b>{b.name}</b><span class="muted num" style="white-space:nowrap">{money(Math.max(0, b.spent))} de {money(b.budgeted)}</span></div>
              <div class="bar" role="img" aria-label="{b.name}: {share.toFixed(0)}% usado"><span style="width:{share}%;--c:{b.spent > b.budgeted ? 'var(--expense)' : categoryColor(b.categoryId)}"></span></div>
            </div>
          {:else}<p class="muted">Aún no asignas presupuesto este mes.</p>{/each}
        </div>
      </article>
    {:else if id === "recientes"}
      <article class="card">
        <div class="card-h"><h2>Últimos movimientos</h2><button class="link" onclick={() => go("movimientos")}>Ver todos</button></div>
        <div class="list">
          {#each o.recentEntries as r (r.id)}
            <div class="row" use:opens={() => showEntry(r, app.today)}>
              <Merchant mark={entryMark(r)} />
              <div class="grow"><p class="title"><button class="edit-name" title="Ver el movimiento" aria-haspopup="dialog">{r.payeeName ?? "Sin comercio"}</button></p><p class="meta">{#if r.categoryId !== null}<button class="text-link" title="Ver movimientos de esta categoría" onclick={() => go(`movimientos?categoria=${r.categoryId}`)}>{r.categoryName}</button>{:else}Sin categoría{/if} · {dayNumber(parseDay(r.date))} {dayMonth(parseDay(r.date))}</p></div>
              <b class="num" class:pos={r.amount > 0}>{money(r.amount, true)}</b>
            </div>
          {:else}<p class="muted">Aún no hay movimientos.</p>{/each}
        </div>
      </article>
    {:else if id === "cuentas"}
      <article class="card">
        <div class="card-h"><h2>Saldo por cuenta</h2></div>
        <div class="list">
          {#each app.accounts.filter(a => !a.closed) as a (a.id)}
            <button class="row" style="width:100%;background:none;border-left:0;border-right:0;border-bottom:0;cursor:pointer;text-align:left;font:inherit;color:inherit" onclick={() => go(`cuenta-${a.id}`)}>
              <AccountBadge account={a} size={34} />
              <div class="grow"><p class="title">{a.name}</p>{#if a.offBudget}<p class="meta">Fuera del presupuesto</p>{/if}</div>
              <b class="num" class:neg={a.balance < 0}>{money(a.balance)}</b>
            </button>
          {:else}<p class="muted">Aún no tienes cuentas.</p>{/each}
        </div>
      </article>
    {:else if id === "deudas"}
      <article class="card">
        <div class="card-h"><h2>Deudas</h2><button class="link" onclick={() => go("deudas")}>Ver todas</button></div>
        {#if data.debts.debts.length}
          <p style="margin:0 0 8px"><span class="muted">Debes</span> <b class="num" style="font-size: var(--text-lg)">{money(data.debts.mine)}</b>{#if data.debts.mine !== data.debts.total}<span class="muted"> de {money(data.debts.total)}</span>{/if}{#if data.debts.monthlyInstallments}<span class="muted"> · {money(data.debts.monthlyInstallments)} al mes a meses</span>{/if}</p>
          <div class="list">
            {#each data.debts.debts as d (d.accountId)}
              {@const pct = Math.min(100, Math.round((d.utilization ?? 0) * 100))}
              <div class="row" style="display:grid;gap:6px">
                <div style="display:flex;justify-content:space-between;gap:8px"><b>{d.name}</b><span class="num">{money(d.debt)}</span></div>
                {#if d.utilization !== null}<div class="bar" role="img" aria-label="{d.name}: usas {pct}% del límite"><span style="width:{pct}%;--c:{pct > 30 ? 'var(--warn)' : 'var(--brand)'}"></span></div>{/if}
                {#if d.overdue}<p class="meta neg" style="margin:0">Pago vencido: {money(d.toAvoidInterest ?? 0)}</p>
                {:else if (d.toAvoidInterest ?? 0) > 0}<p class="meta" style="margin:0">Paga {money(d.toAvoidInterest!)}{d.dueDate ? ` antes del ${dayNumber(parseDay(d.dueDate))} ${dayMonth(parseDay(d.dueDate))}` : ""} para no pagar intereses</p>
                {:else if d.missing.length}<p class="meta" style="margin:0">Completa sus datos para recibir recomendaciones</p>{/if}
              </div>
            {/each}
          </div>
        {:else}<p class="muted">No tienes deudas.</p>{/if}
      </article>
    {:else if id === "deseos"}
      <article class="card">
        <div class="card-h"><h2>Deseos y metas</h2><button class="link" onclick={() => go("deseos")}>Ver todos</button></div>
        <div class="list">
          {#each data.wishes as { wish, plan, items } (wish.id)}
            {@const part = myPart(wish.price, wish.help)}{@const share = part > 0 ? Math.min(100, wish.reserved / part * 100) : 100}
            <div class="row" style="display:grid;gap:6px">
              <div style="display:flex;justify-content:space-between;gap:8px"><b style="display:inline-flex;align-items:center;gap:6px"><Icon name={kindOf(wish.kind).icon} /><button class="edit-name" title="Editar meta" onclick={() => openWish(wish, items)}>{wish.name}</button></b><span class="muted num">{part ? `${money(wish.reserved)} de ${money(part)}` : helpText(wish.help!, 0)}</span></div>
              <div class="bar" role="img" aria-label="{wish.name}: {share.toFixed(0)}% apartado"><span style="width:{share}%;--c:var(--violet)"></span></div>
              {#if plan}<p class="meta" style="margin:0" class:neg={plan.overdue}>{planText(plan)}</p>{/if}
            </div>
          {:else}<p class="muted">Sin deseos guardados.</p>{/each}
        </div>
      </article>
    {/if}
  {/if}
{/snippet}

<style>
  .offer { display: flex; align-items: center; gap: 12px; }
  .offer .title { margin: 0; }
  .offer .meta { margin: 2px 0 0; }

  .dash { display: grid; grid-template-columns: repeat(var(--cols), minmax(0, 1fr)); grid-auto-rows: var(--row); gap: var(--gap); }
  .w { position: relative; min-width: 0; min-height: 0; }
  .w:hover { z-index: 1; } /* a chart tooltip goes over the widget next to it */
  /* Each widget lays itself out from its own size, never from the window's. */
  .body { height: 100%; container: widget / size; }
  .body > :global(.card) { height: 100%; display: flex; flex-direction: column; }
  .body :global(.card-h) { flex: none; }
  .body :global(.card-h h2) { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .body :global(.card-h .link) { flex: none; }
  .body :global(.list), .spend { flex: 1; min-height: 0; overflow-y: auto; align-content: start; scrollbar-width: thin; }

  .body :global(.hero) { justify-content: safe center; }
  .body :global(.hero .money) { font-size: clamp(24px, min(12cqi, 22cqh), 72px); line-height: 1.25; white-space: nowrap; }
  .body .flow { flex: none; }
  .body .legend { grid-template-columns: repeat(auto-fit, minmax(104px, 1fr)); }
  /* One row however many figures there are: a second one does not fit in the default height. */
  @container widget (width >= 540px) { .body .legend { grid: auto / auto-flow auto; justify-content: space-between; gap: 8px; } }
  @container widget (width >= 540px) and (width < 680px) { .body .legend b { font-size: var(--text-md); } }
  @container widget (height < 150px) { .hero .note, .hero .flow { display: none; } }
  @container widget (height < 210px) { .hero .legend { display: none; } }
  @container widget (width < 560px) and (height < 300px) { .hero .legend { display: none; } }
  @container widget (width < 420px) and (height < 420px) { .hero .legend { display: none; } }

  .body .kpis { height: 100%; grid-template-columns: 1fr 1fr; overflow-y: auto; }
  .body .kpis :global(.kpi) { align-content: center; }
  .body .kpis :global(.kpi p) { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .body .kpis :global(.money) { font-size: clamp(15px, 6.2cqi, 24px); }
  @container widget (width >= 540px) { .body .kpis:not(.single) :global(.kpi) { align-content: start; } .body .kpis { grid-template-columns: repeat(4, 1fr); } .body .kpis :global(.money) { font-size: clamp(16px, 2.9cqi, 28px); } }
  @container widget (width < 540px) and (height < 280px) { .kpis :global(.note) { display: none; } }
  @container widget (height < 150px) { .body .kpis :global(.kpi) { padding-block: 12px 4px; gap: 0; } .body .kpis :global(.money) { line-height: 1.3; } }
  .body .kpis.single { grid-template-columns: 1fr; }
  .body .kpis.single :global(.kpi) { padding-block: 6px; }
  .body .kpis.single :global(.money) { font-size: clamp(15px, min(12.5cqi, 24cqh), 48px); }
  @container widget (width >= 200px) { .kpis.single :global(.note) { display: block; } }

  .spend { display: flex; flex-wrap: wrap; gap: 12px 22px; align-items: center; justify-content: center; }
  @container widget (width < 400px) and (height < 400px) { .spend .donut { display: none; } }

  .body .chart { flex: 1; min-height: 0; height: auto; }
  .body .chart .col { min-width: 0; }
  .body .chart .pair { min-height: 0; justify-content: center; width: 100%; }
  .body .chart .pair span { flex: 0 1 14px; }
  .body .chart.dense { gap: 2px; }
  .body .chart.dense .pair { gap: 2px; }
  .body .chart.dense .pair span { flex-basis: 8px; }
  .average { flex: none; display: flex; justify-content: space-between; gap: 8px; margin-top: 14px; padding-top: 14px; border-top: 1px solid var(--border); }
  @container widget (height < 260px) { .average { display: none; } }
  @container widget (width < 360px) { .range { display: none; } }

  /* Editing: entering it moves nothing in the grid, the controls sit on top of each widget. */
  .handle { position: absolute; inset: 0; z-index: 2; padding: 0; border: 1px dashed color-mix(in srgb, var(--brand) 45%, var(--border)); border-radius: var(--r-panel); background: none; cursor: grab; touch-action: none; -webkit-user-select: none; user-select: none; }
  .handle:hover { border-color: var(--brand); }
  .handle:focus-visible { outline: 2px solid var(--brand); outline-offset: 2px; }
  .remove { position: absolute; top: -9px; right: -9px; z-index: 4; min-height: 26px; width: 26px !important; border-radius: 50%; box-shadow: var(--shadow-float); }
  .change { right: 24px; }
  .w.found::after { content: ""; position: absolute; inset: -3px; z-index: 3; border: 2px solid var(--brand); border-radius: var(--r-panel); pointer-events: none; }
  .sizes { position: absolute; left: 6px; bottom: 6px; z-index: 3; box-shadow: var(--shadow-float); opacity: 0; transition: opacity .12s; }
  .sizes button { min-width: 25px; padding: 3px 4px; font-size: var(--text-sm); }
  .sizes button[aria-pressed="true"] { background: var(--brand); color: var(--brand-ink); }
  .w:is(:hover, :focus-within) .sizes { opacity: 1; }
  @media (hover: none) { .sizes { opacity: 1; } }
  .grip { position: absolute; right: 0; bottom: 0; z-index: 4; width: 26px; height: 26px; cursor: nwse-resize; touch-action: none; }
  .grip::after { content: ""; position: absolute; right: 6px; bottom: 6px; width: 12px; height: 12px; border-right: 3px solid var(--brand); border-bottom: 3px solid var(--brand); border-radius: 0 0 var(--r-control) 0; }

  .moving, .moving * { cursor: grabbing !important; -webkit-user-select: none; user-select: none; }
  .moving:has(.sizing), .moving:has(.sizing) * { cursor: nwse-resize !important; }
  .moving :is(.sizes, .remove) { visibility: hidden; }
  .w.dragging { border: 2px dashed var(--brand); border-radius: var(--r-panel); background: var(--brand-soft); }
  .w.dragging > * { opacity: 0; }
  .w.sizing { z-index: 5; }
  .w :global(.size-preview) { position: absolute; left: 0; top: 0; z-index: 3; pointer-events: none; border: 2px solid var(--brand); border-radius: var(--r-panel); background: color-mix(in srgb, var(--brand) 8%, transparent); }
  .w :global(.size-preview)::after { content: attr(data-label); position: absolute; right: 10px; bottom: 10px; padding: 3px 8px; border-radius: var(--r-control); background: var(--brand); color: var(--brand-ink); font-size: var(--text-sm); font-weight: 600; }
  .floating { position: fixed; left: 0; top: 0; z-index: 50; pointer-events: none; will-change: translate; scale: 1.02; border-radius: var(--r-panel); box-shadow: var(--shadow-float); animation: lift .15s ease-out; }
  @keyframes lift { from { scale: 1; box-shadow: none; } }
  @media (prefers-reduced-motion: reduce) { .floating { animation: none; scale: none; } .sizes { transition: none; } }

  .dash-tray { display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 10px 12px; padding: 12px 14px; border: 1px solid var(--border); border-radius: var(--r-panel); background: var(--surface); }
  .dash-tray p { margin: 0; font-size: var(--text-md); }
  .gallery { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 8px; }
</style>
