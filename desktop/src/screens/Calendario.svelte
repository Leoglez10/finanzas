<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import * as api from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { isoDay, money, parseDay } from "../lib/format";
  import { off, viewIs } from "../lib/views.svelte";
  import Icon from "../components/Icon.svelte";
  import Topbar from "../components/Topbar.svelte";

  let first = $state(new Date(app.today.getFullYear(), app.today.getMonth(), 1));
  let all = $state<api.CalendarEvent[]>([]), error = $state("");
  let events = $derived(all.filter(e => !(e.kind === "posted" && off("registrados")) && !(e.kind === "family" && off("familia"))));
  $effect(() => {
    void app.version;
    api.monthCalendar(isoDay(first)).then(e => { all = e; error = ""; }).catch(e => error = String(e));
  });
  const KIND = { cut: "Corte", payment: "Pago", charge: "Cargo", income: "Ingreso", posted: "Registrado", family: "Lo paga tu familia" } as const;
  const label = (e: api.CalendarEvent) => e.payer ? `Lo paga ${e.payer}` : e.estimated ? "Pago · estimado, aún no llega el corte" : KIND[e.kind];
  let byDay = $derived(Map.groupBy(events, e => e.date));
  // Weeks start on Monday; blanks pad the first one.
  let blanks = $derived((first.getDay() + 6) % 7);
  let days = $derived(Array.from({ length: new Date(first.getFullYear(), first.getMonth() + 1, 0).getDate() }, (_, i) => isoDay(new Date(first.getFullYear(), first.getMonth(), i + 1))));
  let title = $derived(first.toLocaleDateString("es-MX", { month: "long", year: "numeric" }).replace(/^./, c => c.toUpperCase()));
  const move = (by: number) => first = new Date(first.getFullYear(), first.getMonth() + by, 1);

  // Hovering a day previews everything in it; clicking opens the same list in a dialog.
  let day = $state("");
  let dayEvents = $derived(byDay.get(day) ?? []);
  let dayTitle = $derived(day && parseDay(day).toLocaleDateString("es-MX", { weekday: "long", day: "numeric", month: "long" }).replace(/^./, c => c.toUpperCase()));
  let pop: HTMLDivElement, dialog: HTMLDialogElement;
  let timer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(timer));
  function hide() { clearTimeout(timer); if (pop?.matches(":popover-open")) pop.hidePopover(); }
  /** The delay lets the pointer travel from the day into the preview. */
  function leave() { clearTimeout(timer); timer = setTimeout(hide, 150); }
  function hover(date: string, anchor: HTMLElement) { clearTimeout(timer); timer = setTimeout(() => void preview(date, anchor), 200); }
  async function preview(date: string, anchor: HTMLElement) {
    if (!anchor.isConnected || dialog.open) return;
    day = date;
    await tick();
    if (!pop.matches(":popover-open")) pop.showPopover();
    const r = anchor.getBoundingClientRect();
    const below = r.bottom + 4 + pop.offsetHeight < innerHeight - 8;
    pop.style.top = `${below ? r.bottom + 4 : Math.max(8, r.top - 4 - pop.offsetHeight)}px`;
    pop.style.left = `${Math.max(8, Math.min(r.left, innerWidth - pop.offsetWidth - 8))}px`;
  }
  async function openDay(date: string) { hide(); day = date; await tick(); dialog.showModal(); }
</script>

<svelte:window onkeydown={e => { if (e.key === "Escape") hide(); }} onscrollcapture={e => { if (e.target !== pop) hide(); }} />

{#snippet detail()}
  <ul class="list">
    {#each dayEvents as e}
      <li class="row"><div class="grow"><p class="title full">{e.name}</p><p class="meta">{label(e)}</p></div>{#if e.amount !== null}<b class="num" class:muted={e.kind === "family"}>{money(e.amount)}</b>{/if}</li>
    {/each}
  </ul>
{/snippet}

<Topbar title="Calendario" sub="Cortes, pagos y cargos">
  {#snippet actions()}
    <button class="btn icon" type="button" aria-label="Mes anterior" onclick={() => move(-1)}><Icon name="left" /></button>
    <b class="month" aria-live="polite">{title}</b>
    <button class="btn icon" type="button" aria-label="Mes siguiente" onclick={() => move(1)}><Icon name="right" /></button>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
<div class="layout">
<div class="part wide"><section class="card" hidden={viewIs("agenda")}>
  <div class="grid" aria-hidden="true">{#each ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"] as d (d)}<small class="muted">{d}</small>{/each}</div>
  <ol class="grid">
    {#each { length: blanks } as _}<li class="blank" aria-hidden="true"></li>{/each}
    {#each days as date (date)}
      <li class:today={date === isoDay(app.today)}>
        {#if byDay.has(date)}
          <button class="day" type="button" aria-haspopup="dialog" onclick={() => openDay(date)}
            onmouseenter={e => hover(date, e.currentTarget)} onmouseleave={leave}>
            <time datetime={date}>{parseDay(date).getDate()}</time>
            {#each byDay.get(date) ?? [] as e}<span class="event {e.kind}">{e.payer ? `${e.name} · lo paga ${e.payer}` : `${KIND[e.kind]} · ${e.name}`}</span>{/each}
          </button>
        {:else}<time datetime={date}>{parseDay(date).getDate()}</time>{/if}
      </li>
    {/each}
  </ol>
</section></div>
<div class="part slim">{#if viewIs("agenda")}<section class="card">
  {#each byDay as [date, list] (date)}
    <div class="agenda" class:past={date < isoDay(app.today)}>
      <h2><time datetime={date}>{parseDay(date).toLocaleDateString("es-MX", { weekday: "long", day: "numeric", month: "long" })}</time>{#if date === isoDay(app.today)}<span class="chip brand">Hoy</span>{/if}</h2>
      <ul class="list">
        {#each list as e}<li class="row"><div class="grow"><p class="title full">{e.name}</p><p class="meta">{label(e)}</p></div>{#if e.amount !== null}<b class="num" class:muted={e.kind === "family"}>{money(e.amount)}</b>{/if}</li>{/each}
      </ul>
    </div>
  {:else}<p class="muted">Nada programado este mes.</p>{/each}
</section>{:else}<section class="card">
  <div class="card-h"><h2>Este mes</h2></div>
  <ul class="list">
    {#each events as e}
      <li class="row"><span class="num muted">{parseDay(e.date).getDate()}</span><div class="grow"><p class="title">{e.name}</p><p class="meta">{label(e)}</p></div>{#if e.amount !== null}<b class="num" class:muted={e.kind === "family"}>{money(e.amount)}</b>{/if}</li>
    {:else}<li class="muted">Nada programado este mes.</li>{/each}
  </ul>
</section>{/if}</div>
</div>

<div bind:this={pop} popover="manual" class="day-pop" role="tooltip" onmouseenter={() => clearTimeout(timer)} onmouseleave={leave}>
  <b>{dayTitle}</b>
  {@render detail()}
</div>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (backdrop click; Escape and the button also close it) -->
<dialog bind:this={dialog} aria-labelledby="day-title" onclick={e => { if (e.target === dialog) dialog.close(); }}>
  <div class="dlg-h"><div><h2 id="day-title">{dayTitle}</h2><p>{dayEvents.length === 1 ? "1 evento" : `${dayEvents.length} eventos`}</p></div>
    <button class="btn icon ghost" type="button" aria-label="Cerrar" onclick={() => dialog.close()}><Icon name="x" /></button></div>
  <div class="dlg-b">{@render detail()}</div>
</dialog>

<style>
  .month { min-width: 11ch; text-align: center; align-self: center; }
  .grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: var(--space-1); list-style: none; padding: 0; margin: 0 0 var(--space-1); }
  li:not(.blank, .row, .muted) { border: 1px solid var(--border); border-radius: 8px; min-height: 72px; padding: 4px; }
  li:not(.blank, .row, .muted):has(> .day) { display: flex; padding: 0; }
  .day { flex: 1; min-width: 0; display: flex; flex-direction: column; justify-content: flex-start; padding: 4px; border: 0; border-radius: 7px; background: none; color: inherit; font: inherit; text-align: left; cursor: pointer; }
  .day:hover { background: var(--surface-2); }
  .day:focus-visible { outline: 2px solid var(--brand); outline-offset: 1px; }
  .day-pop { position: fixed; width: 300px; max-width: calc(100vw - 16px); max-height: calc(100vh - 16px); overflow-y: auto; padding: var(--space-3); }
  .row .title.full { white-space: normal; overflow-wrap: anywhere; }
  .agenda { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-1) var(--space-6); }
  .agenda + .agenda { margin-top: var(--space-2); padding-top: var(--space-2); border-top: 1px solid var(--border); }
  .agenda h2 { flex: 0 1 190px; display: flex; gap: var(--space-2); font-size: var(--text-md); }
  .agenda h2 time { display: inline-block; font-size: inherit; color: inherit; }
  .agenda h2 time::first-letter { text-transform: uppercase; }
  .agenda .list { flex: 1 1 300px; min-width: 0; }
  .agenda.past h2 { color: var(--muted); }
  li.today { border-color: var(--brand); }
  time { font-size: var(--text-sm); color: var(--muted); display: block; }
  .event { display: block; font-size: var(--text-sm); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; border-left: 3px solid var(--brand); padding-left: 4px; margin-top: 2px; }
  .event:is(.posted, .family) { border-left-color: var(--border); color: var(--muted); }
  .list { padding: 0; margin: 0; }
</style>
