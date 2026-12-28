<script lang="ts">
  // Draws a widget made by the user or an agent. It only knows the definition and its numbers: the pieces are the app's.
  import type { WidgetData, WidgetRow, WidgetSpec } from "../lib/api";
  import { app, go } from "../lib/app.svelte";
  import { categoryColor, dayMonth, dayNumber, parseDay } from "../lib/format";
  import { markOf } from "../lib/marks";
  import { amountOf, comparison, labelOf, periodText, routeOf, shade, standing, tokenOf } from "../lib/widgets";
  import AccountBadge from "./AccountBadge.svelte";
  import Icon from "./Icon.svelte";
  import Merchant from "./Merchant.svelte";
  import Money from "./Money.svelte";
  import NetWorthChart from "./NetWorthChart.svelte";

  let { spec, data, error = null }: { spec: WidgetSpec; data: WidgetData | null; error?: string | null } = $props();

  let width = $state(0);
  let rows = $derived(data?.rows ?? []);
  let movements = $derived(spec.source === "movements" && spec.group === "none");
  // Ungrouped, the rows are the movements themselves: money, even when the widget counts them.
  let cells = $derived(movements ? { ...spec, measure: "sum" } : spec);
  let timeline = $derived(spec.source === "netWorth" || ["day", "week", "month", "year"].includes(spec.group));
  // The movements themselves keep their sign; grouped and other amounts only when they can go either way.
  let signed = $derived(movements || spec.kind === "net" && ["movements", "upcoming"].includes(spec.source));
  let total = $derived(data ? amountOf(spec, data.value, spec.kind === "net" && spec.source === "movements") : "");
  let subtitle = $derived(data ? [periodText(spec, data), comparison(data)].filter(Boolean).join(" · ") : "");
  let route = $derived(data && routeOf(spec, data));
  let top = $derived(Math.max(1, ...rows.map(r => Math.abs(r.value)), timeline && spec.goal || 0));
  // The donut of a single debt is its credit line: your part, whoever helps, and what is left.
  let credit = $derived(spec.source === "debts" && rows[0]?.key === "mine");
  let owed = $derived(rows.reduce((s, r) => s + (r.key === "free" ? 0 : r.value), 0));
  const colorOf = (r: WidgetRow, i: number) => credit && r.key !== "mine" ? `color-mix(in srgb, ${r.key === "free" ? "var(--ink) 20%" : `${tokenOf(spec.color === "auto" ? "brand" : spec.color)} 52%`}, var(--surface))` : spec.color === "auto" && (spec.group === "category" || spec.source === "budget") ? categoryColor(r.categoryId) : shade(spec.color, i);
  const barColor = (r: WidgetRow) => signed && spec.color === "auto" ? (r.value < 0 ? "var(--expense)" : "var(--income)") : spec.group === "category" && spec.color === "auto" ? categoryColor(r.categoryId) : tokenOf(spec.color);
  let whole = $derived(rows.reduce((s, r) => s + Math.abs(r.value), 0) || 1);
  // What a limit left out is part of the whole too.
  let base = $derived(!signed && spec.measure === "sum" && data ? Math.max(whole, data.value) : whole);
  const share = (r: WidgetRow) => `${(Math.abs(r.value) / base * 100).toFixed(0)}%`;
  const open = (r?: WidgetRow) => { const to = data && routeOf(spec, data, r); if (to) go(to); };

  let slices = $derived.by(() => {
    const list = rows.filter(r => r.value > 0).map((r, i) => ({ row: r as WidgetRow | undefined, name: labelOf(named, r, true), value: r.value, color: colorOf(r, i) }));
    const rest = base - list.reduce((s, x) => s + x.value, 0);
    return rest > 0 && data && data.totalRows > rows.length ? [...list, { row: undefined, name: "Otros", value: rest, color: "var(--muted)" }] : list;
  });
  let stops = $derived.by(() => {
    let at = 0;
    return slices.map(s => { const from = at; at += s.value / base * 100; return `${s.color} ${from}% ${at}%`; }).join(",") || "var(--surface-2) 0 100%";
  });
  // Net worth over a long time comes by month without being asked to.
  let named = $derived(spec.source === "netWorth" && spec.group === "none" && rows.length > 1 && rows.every(r => r.key.endsWith("-01")) ? { ...spec, group: "month" } : spec);
  // Axis labels: as many as fit, evenly spaced.
  let every = $derived(Math.max(1, Math.ceil(rows.length * 40 / Math.max(120, width - 32))));
  let ticks = $derived(rows.flatMap((r, i) => i % every === 0 && i < rows.length - every / 2 ? [{ i, name: labelOf(named, r) }] : []));
  const about = (r: WidgetRow) => [r.detail, r.date && !timeline ? `${+dayNumber(parseDay(r.date))} ${dayMonth(parseDay(r.date))}` : "", spec.showShare && !movements ? share(r) : ""].filter(Boolean).join(" · ");
</script>

{#snippet mark(r: WidgetRow)}
  {@const account = r.accountId !== null && (spec.source === "accounts" || spec.source === "debts" || spec.group === "account") ? app.accounts.find(a => a.id === r.accountId) : undefined}
  {#if account}<AccountBadge {account} size={34} />
  {:else if spec.source === "wishes"}<Merchant mark={{ icon: "star" }} />
  {:else if spec.source === "family"}<Merchant mark={{ icon: "users" }} />
  {:else if !timeline && spec.group !== "weekday"}
    <Merchant mark={markOf(spec.group === "category" || spec.source === "budget" ? { name: null, category: r.label } : { name: r.label, category: r.detail, shop: r.shop, amount: movements ? r.value : -1, fallback: movements ? undefined : ["upcoming", "subscriptions"].includes(spec.source) ? "repeat" : "bag" })} />{/if}
{/snippet}
{#snippet empty()}<p class="muted">{spec.source === "movements" ? "Sin movimientos que mostrar." : "Nada que mostrar todavía."}</p>{/snippet}

<!-- The color comes from outside the card: a solid one redefines the tokens inside, this one included. -->
<div class="paint" style="--c:{tokenOf(spec.color)}">
<article class="card own {spec.background}" class:dense={spec.dense} bind:clientWidth={width}>
  {#if spec.showTitle || spec.icon}
    <div class="card-h">
      {#if spec.icon}<span class="ic sm mark"><Icon name={spec.icon} /></span>{/if}
      {#if spec.showTitle}<h2>{spec.title}</h2>{/if}
      {#if route && spec.component !== "figure"}<button class="link" type="button" aria-label="Ver {spec.title}" onclick={() => open()}>Ver</button>{/if}
    </div>
  {/if}
  {#if error || !data}<p class="err" role="alert">{error ?? "No se pudo calcular"}</p>
  {:else if spec.component === "text"}<p class="text">{spec.note}</p>
  {:else}
    {#if spec.component === "figure"}
      {#snippet number()}
        {#if spec.measure !== "count" && spec.decimals && spec.kind !== "net"}<Money cents={data.value} />{:else}<p class="money">{total}</p>{/if}
        {#if spec.showTotal && subtitle}<p class="sub when">{subtitle}</p>{/if}
        {#if spec.source === "debts" && rows.length === 1 && rows[0].detail}<p class="sub">{rows[0].detail}</p>{/if}
        {#if data.goal}{@const s = standing(spec, data.value, data.goal)}<p class="sub" style="color:{s.color}">{s.text}</p>{/if}
      {/snippet}
      {#if route}<button class="figure" class:aimed={!!data.goal} type="button" title="Ver de dónde sale" onclick={() => open()}>{@render number()}</button>{:else}<div class="figure" class:aimed={!!data.goal}>{@render number()}</div>{/if}
    {:else}
      {#if spec.showTotal && !(spec.component === "progress" && spec.goal) && spec.component !== "donut"}<p class="total"><b class="num">{total}</b> <span class="muted">{subtitle}</span></p>{/if}
      {#if spec.component === "progress" && spec.goal}
        {@const s = standing(spec, data.value, spec.goal)}
        <div class="one">
          <p class="money">{total}{" "}<small>de {amountOf(spec, spec.goal)}</small></p>
          <div class="bar" role="img" aria-label="{spec.title}: {s.share.toFixed(0)}%"><span style="width:{s.share}%;--c:{s.color}"></span></div>
          <p class="sub">{s.text}{#if spec.showShare}{` · ${s.share.toFixed(0)}%`}{/if}{#if spec.showTotal && subtitle}{` · ${subtitle}`}{/if}</p>
        </div>
      {:else if !rows.length}{@render empty()}
      {:else if spec.component === "progress"}
        <div class="list">
          {#each rows as r, i (r.key)}
            {@const s = r.target ? standing({ ...spec, goalKind: spec.source === "wishes" ? "target" : "limit" }, r.value, r.target) : null}
            <div class="row goal">
              <div class="pair-of"><button class="edit-name" type="button" onclick={() => open(r)}>{r.label}</button><span class="muted num">{amountOf(spec, Math.max(0, r.value))}{r.target ? ` de ${amountOf(spec, r.target)}` : ""}</span></div>
              {#if s}<div class="bar" role="img" aria-label="{r.label}: {s.share.toFixed(0)}%"><span style="width:{s.share}%;--c:{s.color === tokenOf(spec.color) ? colorOf(r, i) : s.color}"></span></div>
                <p class="meta">{s.text}{#if spec.showShare}{` · ${s.share.toFixed(0)}%`}{/if}{#if spec.source === "debts" && r.detail}{` · ${r.detail}`}{/if}</p>{/if}
            </div>
          {/each}
        </div>
      {:else if spec.component === "bars"}
        <div class="list">
          {#each rows as r (r.key)}
            <div class="row goal">
              <div class="pair-of"><button class="edit-name" type="button" onclick={() => open(r)}>{labelOf(named, r, true)}</button><span class="num">{#if spec.showShare}<span class="muted share">{share(r)}</span>{/if}{amountOf(cells, r.value, signed)}</span></div>
              <div class="bar" aria-hidden="true"><span style="width:{Math.abs(r.value) / top * 100}%;--c:{barColor(r)}"></span></div>
            </div>
          {/each}
        </div>
      {:else if spec.component === "columns"}
        <div class="chart" class:dense={rows.length > 14}>
          {#each rows as r, i (r.key)}
            {@const name = labelOf(named, r, true)}
            <button class="col" type="button" onclick={() => open(r)} aria-label="{name}: {amountOf(cells, r.value, signed)}">
              <span class="pair" style:--goal={timeline && spec.goal ? `${spec.goal / top * 100}%` : null}><span style="height:{Math.abs(r.value) / top * 100}%;background:{barColor(r)}"></span></span>
              <small>{i % every === 0 ? labelOf(named, r) : "\u00a0"}</small>
              <span class="tip" class:first={i < rows.length / 4} class:last={i >= rows.length * 3 / 4} aria-hidden="true"><b>{name}</b><span>{amountOf(cells, r.value, signed)}</span></span>
            </button>
          {/each}
        </div>
      {:else if spec.component === "line"}
        {#if rows.length > 1}
          <div class="line"><NetWorthChart days={rows.map(r => ({ date: r.key, netWorth: r.value }))} goal={spec.goal} {ticks} label="{spec.title}, punto por punto" amount={n => amountOf(spec, n)}
            title={iso => labelOf(named, { key: iso, label: iso }, true)}
            note={i => i && rows[i - 1].value !== rows[i].value ? `${amountOf(spec, rows[i].value - rows[i - 1].value, true)} contra el anterior` : "Sin cambio"} /></div>
        {:else}<p class="muted">Hace falta más de un punto para dibujar la línea.</p>{/if}
      {:else if spec.component === "donut"}
        <div class="spend">
          <div class="donut" style="background:conic-gradient({stops})" role="img" aria-label={spec.title}><div>{#if spec.showTotal}<span><b class="num">{total}</b><small>{credit ? rows.some(r => r.key === "help") ? "debes tú" : "debes" : periodText(spec, data)}</small></span>{/if}</div></div>
          <div class="cats">
            {#each slices as s (s.row?.key ?? "otros")}
              <button class="cat" type="button" style="--c:{s.color}" onclick={() => open(s.row)}><i></i><span>{s.name}</span><span class="muted num">{#if spec.showShare}{(s.value / base * 100).toFixed(0)}%{/if}</span><b class="num">{amountOf(cells, s.value)}</b></button>
            {/each}
            {#if credit && data.goal}<p class="credit">Límite {amountOf(spec, data.goal)} · {(owed / data.goal * 100).toFixed(0)}% usado{rows[0].date ? ` · vence ${+dayNumber(parseDay(rows[0].date))} ${dayMonth(parseDay(rows[0].date))}` : ""}</p>{/if}
          </div>
        </div>
      {:else if spec.component === "table"}
        <div class="scroll"><table>
          <thead><tr><th scope="col">{movements ? "Movimiento" : "Concepto"}</th>{#if !movements && spec.source === "movements" && spec.measure !== "count"}<th scope="col" class="r">Cuántos</th>{/if}{#if rows.some(r => r.target)}<th scope="col" class="r">De</th>{/if}{#if spec.showShare}<th scope="col" class="r">Parte</th>{/if}<th scope="col" class="r">{cells.measure === "count" ? "Cuántos" : "Monto"}</th></tr></thead>
          <tbody>
            {#each rows as r (r.key)}
              <tr><td><button class="edit-name" type="button" onclick={() => open(r)}>{labelOf(named, r, true)}</button></td>{#if !movements && spec.source === "movements" && spec.measure !== "count"}<td class="r num">{r.count}</td>{/if}{#if rows.some(x => x.target)}<td class="r num">{r.target ? amountOf(spec, r.target) : "–"}</td>{/if}{#if spec.showShare}<td class="r num">{share(r)}</td>{/if}<td class="r num" class:pos={signed && r.value > 0}>{amountOf(cells, r.value, signed)}</td></tr>
            {/each}
          </tbody>
        </table></div>
      {:else}
        <div class="list">
          {#each rows as r (r.key)}
            {@const meta = about(r)}
            <div class="row">
              {#if spec.showIcons}{@render mark(r)}{/if}
              <div class="grow"><p class="title"><button class="edit-name" type="button" onclick={() => open(r)}>{labelOf(named, r, true)}</button></p>{#if meta && !spec.dense}<p class="meta">{meta}</p>{/if}</div>
              <b class="num" class:pos={signed && r.value > 0}>{amountOf(cells, r.value, signed)}</b>
            </div>
          {/each}
        </div>
      {/if}
    {/if}
    {#if spec.note}<p class="sub note">{spec.note}</p>{/if}
  {/if}
</article>
</div>

<style>
  .paint { display: contents; }
  .own { height: 100%; display: flex; flex-direction: column; overflow: hidden; }
  .own:has(.chart, .line) { overflow: visible; } /* the detail of a point goes over the widget next to it */
  .card-h { flex: none; }
  .card-h h2 { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mark { color: var(--c); }
  .soft { background: color-mix(in srgb, var(--c) 10%, var(--surface)); border-color: color-mix(in srgb, var(--c) 24%, var(--border)); }
  .soft .donut > div { background: color-mix(in srgb, var(--c) 10%, var(--surface)); }
  /* A full color: everything inside becomes shades of white on it, whatever the theme. */
  .solid { --surface: light-dark(color-mix(in srgb, var(--c) 62%, black), color-mix(in srgb, var(--c) 42%, black)); --surface-2: color-mix(in srgb, white 16%, transparent); --border: color-mix(in srgb, white 20%, transparent); --ink: white; --muted: color-mix(in srgb, white 78%, transparent);
    --brand: white; --brand-soft: color-mix(in srgb, white 16%, transparent); --income: white; --expense: white; --warn: white; --line: white; --bar: white; border-color: transparent; color: var(--ink); }
  .solid .bar span, .solid .pair > span { --c: white !important; background: white !important; }
  .solid .mark, .solid .err { color: white; }

  .total { flex: none; margin-bottom: var(--space-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .total b { font-size: var(--text-lg); }
  .sub { font-size: var(--text-sm); color: var(--muted); }
  .note { flex: none; margin-top: var(--space-2); }
  .text { flex: 1; min-height: 0; overflow-y: auto; white-space: pre-line; font-size: var(--text-lg); overflow-wrap: anywhere; }
  .figure { flex: 1; min-height: 0; display: grid; align-content: center; width: 100%; padding: 0; border: 0; background: none; font: inherit; color: inherit; text-align: left; overflow: hidden; }
  button.figure { cursor: pointer; border-radius: var(--r-control); }
  button.figure:focus-visible { outline-offset: -2px; }
  .figure :global(.money), .one .money { font-size: clamp(16px, min(12.5cqi, 24cqh), 56px); line-height: 1.25; white-space: nowrap; color: var(--c); }
  .own:not(.solid) .figure :global(.money) { color: var(--number, var(--ink)); }
  .solid :global(.money) { color: white !important; }
  .figure .sub { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .one { flex: 1; min-height: 0; display: grid; align-content: center; gap: var(--space-2); }
  .own .one .money { color: var(--ink); font-size: clamp(14px, min(8cqi, 22cqh), 44px); white-space: normal; }
  .one .money small { font-size: .5em; }

  .list, .spend, .scroll { flex: 1; min-height: 0; overflow-y: auto; align-content: start; scrollbar-width: thin; }
  .row.goal { display: grid; gap: 6px; }
  .row.goal .meta { margin: 0; }
  .pair-of { display: flex; justify-content: space-between; gap: var(--space-2); }
  .pair-of .num { white-space: nowrap; }
  .pair-of .edit-name { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .dense .row { padding-block: 3px; }
  .dense td { padding-block: 2px; }
  .dense .list :global(.merchant) { scale: .8; margin-block: -4px; }
  .scroll td { white-space: nowrap; }
  .scroll td:first-child { width: 60%; max-width: 0; overflow: hidden; }
  .scroll :is(td, th) { padding-inline: 6px; }
  .share { margin-right: 8px; }
  .scroll td .edit-name { max-width: 100%; overflow: hidden; text-overflow: ellipsis; }

  .chart { flex: 1; min-height: 0; height: auto; }
  .chart .col { min-width: 0; grid-template-columns: minmax(0, 1fr); }
  .chart small { white-space: nowrap; }
  .chart .pair { position: relative; min-height: 0; width: 100%; justify-content: center; }
  .chart .pair > span { flex: 0 1 28px; }
  .chart .pair::before { content: ""; position: absolute; left: -3px; right: -3px; bottom: var(--goal); border-top: var(--goal, 0) none; }
  .chart .pair[style*="--goal"]::before { border-top: 1px dashed var(--muted); }
  .chart.dense { gap: 1px; }
  .chart.dense .col { padding-inline: 0; }
  .tip.first { left: 0; translate: 0; }
  .tip.last { left: auto; right: 0; translate: 0; }
  .line { flex: 1; min-height: 60px; container-type: size; --plot-height: calc(100cqh - 24px); }
  .own:not(.solid) .line { --line: var(--c); }
  .spend { display: flex; flex-wrap: wrap; gap: 12px 22px; align-items: center; justify-content: center; }
  .credit { margin: 0; padding: 2px 8px; font-size: var(--text-sm); color: var(--muted); }

  @container widget (width < 400px) and (height < 400px) { .spend .donut { display: none; } }
  @container widget (height < 150px) { .own { padding-block: 10px; } .own .card-h { margin-bottom: 2px; } .figure :global(.money), .one .money { font-size: clamp(15px, min(12.5cqi, 24cqh), 32px); } .note, .aimed .when { display: none; } }
  @container widget (width < 200px) { .own { padding-inline: 12px; } }
</style>
