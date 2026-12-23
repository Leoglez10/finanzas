<script lang="ts">
  import * as api from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { isoDay, money, parseDay } from "../lib/format";
  import Icon from "../components/Icon.svelte";
  import Topbar from "../components/Topbar.svelte";

  let first = $state(new Date(app.today.getFullYear(), app.today.getMonth(), 1));
  let events = $state<api.CalendarEvent[]>([]), error = $state("");
  $effect(() => {
    void app.version;
    api.monthCalendar(isoDay(first)).then(e => { events = e; error = ""; }).catch(e => error = String(e));
  });
  const KIND = { cut: "Corte", payment: "Pago", charge: "Cargo", income: "Ingreso", posted: "Registrado", family: "Lo paga tu familia" } as const;
  const label = (e: api.CalendarEvent) => e.payer ? `Lo paga ${e.payer}` : KIND[e.kind];
  let byDay = $derived(Map.groupBy(events, e => e.date));
  // Weeks start on Monday; blanks pad the first one.
  let blanks = $derived((first.getDay() + 6) % 7);
  let days = $derived(Array.from({ length: new Date(first.getFullYear(), first.getMonth() + 1, 0).getDate() }, (_, i) => isoDay(new Date(first.getFullYear(), first.getMonth(), i + 1))));
  let title = $derived(first.toLocaleDateString("es-MX", { month: "long", year: "numeric" }).replace(/^./, c => c.toUpperCase()));
  const move = (by: number) => first = new Date(first.getFullYear(), first.getMonth() + by, 1);
</script>

<Topbar title="Calendario" sub="Cortes, pagos y cargos">
  {#snippet actions()}
    <button class="btn icon" type="button" aria-label="Mes anterior" onclick={() => move(-1)}><Icon name="left" /></button>
    <b class="month" aria-live="polite">{title}</b>
    <button class="btn icon" type="button" aria-label="Mes siguiente" onclick={() => move(1)}><Icon name="right" /></button>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
<section class="card">
  <div class="grid" aria-hidden="true">{#each ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"] as d (d)}<small class="muted">{d}</small>{/each}</div>
  <ol class="grid">
    {#each { length: blanks } as _}<li class="blank" aria-hidden="true"></li>{/each}
    {#each days as date (date)}
      <li class:today={date === isoDay(app.today)}>
        <time datetime={date}>{parseDay(date).getDate()}</time>
        {#each byDay.get(date) ?? [] as e}<span class="event {e.kind}" title="{label(e)}: {e.name}{e.amount !== null ? ` · ${money(e.amount)}` : ''}">{e.payer ? `${e.name} · lo paga ${e.payer}` : `${label(e)} · ${e.name}`}</span>{/each}
      </li>
    {/each}
  </ol>
</section>
<section class="card">
  <div class="card-h"><h2>Este mes</h2></div>
  <ul class="list">
    {#each events as e}
      <li class="row"><span class="num muted">{parseDay(e.date).getDate()}</span><div class="grow"><p class="title">{e.name}</p><p class="meta">{label(e)}</p></div>{#if e.amount !== null}<b class="num" class:muted={e.kind === "family"}>{money(e.amount)}</b>{/if}</li>
    {:else}<li class="muted">Nada programado este mes.</li>{/each}
  </ul>
</section>

<style>
  .month { min-width: 11ch; text-align: center; align-self: center; }
  .grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: var(--space-1); list-style: none; padding: 0; margin: 0 0 var(--space-1); }
  li:not(.blank, .row, .muted) { border: 1px solid var(--border); border-radius: 8px; min-height: 72px; padding: 4px; }
  li.today { border-color: var(--brand); }
  time { font-size: var(--text-sm); color: var(--muted); display: block; }
  .event { display: block; font-size: var(--text-sm); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; border-left: 3px solid var(--brand); padding-left: 4px; margin-top: 2px; }
  .event:is(.posted, .family) { border-left-color: var(--border); color: var(--muted); }
  .list { padding: 0; margin: 0; }
</style>
