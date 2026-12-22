<script lang="ts">
  import * as api from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { isoDay, money, parseDay } from "../lib/format";
  import { toast } from "../lib/undo.svelte";
  import Icon from "../components/Icon.svelte";
  import Kpi from "../components/Kpi.svelte";
  import Topbar from "../components/Topbar.svelte";

  let month = $state(isoDay(app.today).slice(0, 7));
  let data = $state<api.Report | null>(null), error = $state("");
  $effect(() => {
    void app.version;
    api.report(`${month}-01`).then(r => { data = r; error = ""; }).catch(e => error = String(e));
  });
  let top = $derived(Math.max(1, ...(data?.months ?? []).flatMap(m => [m.income, m.spending])));
  let categoryTop = $derived(Math.max(1, ...(data?.categories ?? []).map(c => c.current + c.covered)));
  let now = $derived(data?.months.at(-1));
  let anyCovered = $derived((data?.months ?? []).some(m => m.covered > 0));

  let line = $derived.by(() => {
    const values = (data?.months ?? []).map(m => m.netWorth);
    if (values.length < 2) return "";
    const low = Math.min(...values), span = Math.max(...values) - low || 1;
    return values.map((v, i) => `${(i / (values.length - 1)) * 300},${58 - ((v - low) / span) * 56}`).join(" ");
  });
  const label = (m: string) => parseDay(`${m}-01`).toLocaleDateString("es-MX", { month: "short", year: "2-digit" });
  async function download() {
    try { if (await api.exportCsv()) toast("Movimientos exportados"); } catch (e) { toast(String(e)); }
  }
</script>

<Topbar title="Reportes" sub="Cómo vas contra los meses anteriores">
  {#snippet actions()}
    <input class="input" type="month" aria-label="Mes del reporte" bind:value={month} />
    <button class="btn" type="button" onclick={download}><Icon name="upload" />Exportar CSV</button>
  {/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if data && now}
  {#if anyCovered}
    <section class="kpis">
      <Kpi label="Lo que cuesta tu vida" cents={now.spending + now.covered} note="Con lo que te cubren" />
      <Kpi label="Sale de tu bolsillo" cents={now.spending} />
      <Kpi label={`Cubierto por ${data.coveredBy.length === 1 ? data.coveredBy[0].name : "tu familia"}`} cents={now.covered}
        note={data.coveredBy.length > 1 ? data.coveredBy.map(c => `${c.name} ${money(c.amount)}`).join(" · ") : ""} />
    </section>
  {/if}
  <article class="card">
    <div class="card-h"><h2>Patrimonio</h2><b class="num end">{money(now.netWorth)}</b></div>
    {#if line}<svg viewBox="0 0 300 60" preserveAspectRatio="none" role="img" aria-label="Patrimonio de los últimos doce meses; el detalle está en la tabla"><polyline points={line} /></svg>{/if}
  </article>
  <article class="card">
    <div class="card-h"><h2>Mes contra mes</h2></div>
    <table>
      <thead><tr><th>Mes</th><th>Entradas</th><th>Salidas</th>{#if anyCovered}<th>Cubierto</th>{/if}<th class="r">Patrimonio</th></tr></thead>
      <tbody>
        {#each data.months.toReversed() as m (m.month)}
          <tr><th scope="row">{label(m.month)}</th>
            <td><span class="num">{money(m.income)}</span><div class="bar"><span style="width:{m.income / top * 100}%;--c:var(--muted)"></span></div></td>
            <td><span class="num">{money(m.spending)}</span><div class="bar"><span style="width:{m.spending / top * 100}%"></span></div></td>
            {#if anyCovered}<td class="num">{money(m.covered)}</td>{/if}
            <td class="r num">{money(m.netWorth)}</td></tr>
        {/each}
      </tbody>
    </table>
  </article>
  <article class="card">
    <div class="card-h"><h2>Por categoría</h2></div>
    {#each data.categories as c (c.name)}
      <div class="item"><div class="line"><span>{c.name}</span><b class="num">{money(c.current + c.covered)}</b></div>
        <div class="bar"><span style="width:{(c.current + c.covered) / categoryTop * 100}%"></span></div>
        <small class="muted num">Mes anterior {money(c.previous + c.previousCovered)}{c.covered ? ` · Te cubrieron ${money(c.covered)}` : ""}</small></div>
    {:else}<p class="muted">Sin gastos en estos dos meses.</p>{/each}
  </article>
  <article class="card">
    <div class="card-h"><h2>Por comercio</h2></div>
    <ul class="list">
      {#each data.payees.slice(0, 15) as p (p.name)}
        <li class="row"><div class="grow"><p class="title">{p.name}</p><p class="meta">{p.count} movimiento{p.count === 1 ? "" : "s"}</p></div><b class="num">{money(p.amount)}</b></li>
      {:else}<li class="muted">Sin gastos este mes.</li>{/each}
    </ul>
  </article>
{/if}

<style>
  svg { width: 100%; height: 72px; }
  polyline { fill: none; stroke: var(--brand); stroke-width: 2; vector-effect: non-scaling-stroke; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: var(--space-1) var(--space-2); font-weight: 500; }
  thead th { font-size: var(--text-sm); color: var(--muted); }
  .r { text-align: right; }
  .end { margin-left: auto; }
  .item + .item { margin-top: var(--space-3); }
  .line { display: flex; justify-content: space-between; margin-bottom: var(--space-1); }
  .list { padding: 0; margin: 0; }
</style>
