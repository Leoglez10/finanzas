<script lang="ts">
  import * as api from "../lib/api";
  import { app, go } from "../lib/app.svelte";
  import { isoDay, money, parseDay } from "../lib/format";
  import { toast } from "../lib/undo.svelte";
  import { off, viewIs } from "../lib/views.svelte";
  import Icon from "../components/Icon.svelte";
  import Kpi from "../components/Kpi.svelte";
  import NetWorthChart from "../components/NetWorthChart.svelte";
  import Topbar from "../components/Topbar.svelte";

  let month = $state(isoDay(app.today).slice(0, 7));
  let data = $state<api.Report | null>(null), error = $state("");
  $effect(() => {
    void app.version;
    api.report(`${month}-01`).then(r => { data = r; error = ""; }).catch(e => error = String(e));
  });
  let top = $derived(Math.max(1, ...(data?.months ?? []).flatMap(m => [m.income, m.spending])));
  let categoryTop = $derived(Math.max(1, ...(data?.categories ?? []).map(c => c.current + c.covered)));
  // "Comparar": what changed the most first.
  let changes = $derived((data?.categories ?? []).map(c => ({ name: c.name, now: c.current + c.covered, before: c.previous + c.previousCovered }))
    .sort((a, b) => Math.abs(b.now - b.before) - Math.abs(a.now - a.before)));
  let now = $derived(data?.months.at(-1));
  let anyCovered = $derived((data?.months ?? []).some(m => m.covered > 0));

  // The line stops today: the rest of the month has not happened.
  let days = $derived((data?.days ?? []).filter(d => d.date <= isoDay(app.today)));
  const label = (m: string) => parseDay(`${m}-01`).toLocaleDateString("es-MX", { month: "short", year: "2-digit" });
  type Month = api.Report["months"][number];
  // Newest first; two or more quiet months in a row share one line.
  let rows = $derived.by(() => {
    const months = data?.months ?? [], list: { from: string; to: string; quiet: boolean; m: Month }[] = [];
    months.forEach((m, i) => {
      const before = months[i - 1]?.netWorth ?? data?.days[0]?.netWorth;
      const quiet = !m.income && !m.spending && !m.covered && m.netWorth === before, last = list.at(-1);
      if (quiet && last?.quiet) { last.to = m.month; last.m = m; } else list.push({ from: m.month, to: m.month, quiet, m });
    });
    return list.reverse();
  });
  // The months under the pointer or the keyboard, lit up on the net worth line.
  let marked = $state<{ from: string; to: string } | null>(null);
  const span = (from: string, to: string) => `${from.slice(0, 4) === to.slice(0, 4) ? label(from).replace(/\s\d+$/, "") : label(from)} – ${label(to)}`;
  async function download() {
    try { if (await api.exportCsv()) toast("Movimientos exportados"); } catch (e) { toast(String(e)); }
  }
</script>

{#snippet amount(cents: number)}<td class="r num" class:zero={!cents}>{cents ? money(cents) : "–"}</td>{/snippet}

<Topbar title="Reportes" sub="Cómo vas contra los meses anteriores">
  {#snippet actions()}
    <input class="input" type="month" aria-label="Mes del reporte" bind:value={month} />
    <button class="btn" type="button" onclick={download}><Icon name="upload" />Exportar CSV</button>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if data && now}
  {#if anyCovered}
    <section class="kpis" hidden={off("totales")}>
      <Kpi label="Lo que cuesta tu vida" cents={now.spending + now.covered} note="Con lo que te cubren" />
      <Kpi label="Sale de tu bolsillo" cents={now.spending} />
      <Kpi label={`Cubierto por ${data.coveredBy.length === 1 ? data.coveredBy[0].name : "tu familia"}`} cents={now.covered}
        note={data.coveredBy.length > 1 ? data.coveredBy.map(c => `${c.name} ${money(c.amount)}`).join(" · ") : ""} />
    </section>
  {/if}
  {#if !off("patrimonio")}<article class="card">
    <div class="card-h"><h2>Patrimonio</h2><b class="num end">{money(days.at(-1)?.netWorth ?? now.netWorth)}</b></div>
    {#if days.length > 1}<NetWorthChart {days} {marked} />{/if}
  </article>{/if}
  <article class="card compare" hidden={off("meses")}>
    <div class="card-h"><h2>Mes contra mes</h2></div>
    <table>
      <thead><tr><th>Mes</th><th class="bars"><span class="key in">Entradas</span> <span class="key out">Salidas</span></th><th class="r">Entradas</th><th class="r">Salidas</th><th class="r">Te quedó</th>{#if anyCovered}<th class="r">Cubierto</th>{/if}<th class="r">Patrimonio</th></tr></thead>
      <tbody>
        {#each rows as { from, to, m } (from)}
          {#if from !== to}
            <tr class="quiet" onmouseenter={() => marked = { from, to }} onmouseleave={() => marked = null}>
              <th scope="row">{span(from, to)}</th><td class="bars"></td>
              <td class="r" colspan={anyCovered ? 4 : 3}>Sin entradas ni salidas</td>
              <td class="r num">{money(m.netWorth)}</td></tr>
          {:else}
            {@const left = m.income - m.spending}
            <!-- The button carries the keyboard and the name; its click bubbles to the row. -->
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <tr class="open" onclick={() => go(`movimientos?mes=${m.month.replace("-", "")}`)}
              onmouseenter={() => marked = { from, to }} onmouseleave={() => marked = null} onfocusin={() => marked = { from, to }} onfocusout={() => marked = null}>
              <th scope="row"><button type="button" class="text-link" title="Ver los movimientos del mes" aria-label="Ver los movimientos de {label(m.month)}">{label(m.month)}</button></th>
              <td class="bars" aria-hidden="true"><span class="in" style="width:{m.income / top * 100}%"></span><span class="out" style="width:{m.spending / top * 100}%"></span></td>
              {@render amount(m.income)}{@render amount(m.spending)}
              <td class="r num left" class:pos={left > 0} class:neg={left < 0} class:zero={!left}>{left ? money(left, true) : "–"}</td>
              {#if anyCovered}{@render amount(m.covered)}{/if}
              <td class="r num">{money(m.netWorth)}</td></tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </article>
  <div class="layout">
  <article class="card compare" hidden={off("categorias")}>
    <div class="card-h"><h2>Por categoría</h2></div>
    {#if viewIs("comparar") && data.categories.length}
      <table>
        <thead><tr><th>Categoría</th><th class="r">Mes anterior</th><th class="r">Este mes</th><th class="r">Diferencia</th></tr></thead>
        <tbody>
          {#each changes as c (c.name)}
            <tr><th scope="row" class="wrap">{c.name}</th>{@render amount(c.before)}{@render amount(c.now)}
              <td class="r num" class:neg={c.now > c.before} class:pos={c.now < c.before} class:zero={c.now === c.before}>{c.now === c.before ? "–" : money(c.now - c.before, true)}</td></tr>
          {/each}
        </tbody>
      </table>
    {:else}{#each data.categories as c (c.name)}
      <div class="item"><div class="line"><span>{c.name}</span><b class="num">{money(c.current + c.covered)}</b></div>
        <div class="bar"><span style="width:{(c.current + c.covered) / categoryTop * 100}%"></span></div>
        <small class="muted num">Mes anterior {money(c.previous + c.previousCovered)}{c.covered ? ` · Te cubrieron ${money(c.covered)}` : ""}</small></div>
    {:else}<p class="muted">Sin gastos en estos dos meses.</p>{/each}{/if}
  </article>
  <article class="card" hidden={off("comercios")}>
    <div class="card-h"><h2>Por comercio</h2></div>
    <ul class="list">
      {#each data.payees.slice(0, 15) as p (p.name)}
        <li class="row"><div class="grow"><p class="title">{p.name}</p><p class="meta">{p.count} movimiento{p.count === 1 ? "" : "s"}</p></div><b class="num">{money(p.amount)}</b></li>
      {:else}<li class="muted">Sin gastos este mes.</li>{/each}
    </ul>
  </article>
  </div>
{/if}

<style>
  table { width: 100%; border-collapse: collapse; }
  .compare { container-type: inline-size; }
  th, td { text-align: left; padding: var(--space-2); font-weight: 500; white-space: nowrap; }
  thead th { font-size: var(--text-sm); color: var(--muted); }
  input[type="month"] { width: auto; min-height: 36px; }
  .r { text-align: right; }
  .wrap { white-space: normal; overflow-wrap: anywhere; }
  tbody th { border-bottom: 1px solid var(--border); }
  tbody tr:last-child > * { border-bottom: 0; }
  tr.open { cursor: pointer; }
  tr.open:hover > *, tr.open:focus-within > *, tr.quiet:hover > * { background: var(--surface-2); }
  .quiet > *, .zero { color: var(--muted); }
  .left { font-weight: 600; }
  .bars { width: 30%; }
  td.bars span { display: block; height: 6px; border-radius: 99px; }
  td.bars .out { margin-top: 2px; }
  td.bars .in { background: var(--income); }
  td.bars .out { background: var(--expense); }
  .key::before { content: ""; display: inline-block; width: 8px; height: 8px; margin-right: var(--space-1); border-radius: 50%; background: var(--income); }
  .key.out { margin-left: var(--space-2); }
  .key.out::before { background: var(--expense); }
  @container (max-width: 680px) { .bars { display: none; } }
  .end { margin-left: auto; }
  .item + .item { margin-top: var(--space-3); }
  .line { display: flex; justify-content: space-between; margin-bottom: var(--space-1); }
  .list { padding: 0; margin: 0; }
</style>
