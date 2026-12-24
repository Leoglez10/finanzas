<script lang="ts">
  import { dayMonth, money, parseDay } from "../lib/format";

  let { days, marked = null }: { days: { date: string; netWorth: number }[]; marked?: { from: string; to: string } | null } = $props();

  let at = $state<number | null>(null);
  let last = $derived(days.length - 1);
  let index = $derived(at === null ? null : Math.min(at, last));
  let low = $derived(Math.min(...days.map(d => d.netWorth)));
  let span = $derived(Math.max(...days.map(d => d.netWorth)) - low || 1);
  const x = (i: number) => (i / last) * 100;
  const y = (value: number) => 96 - ((value - low) / span) * 92;
  let line = $derived(days.map((d, i) => `${x(i)},${y(d.netWorth)}`).join(" "));
  let months = $derived(days.flatMap((d, i) => d.date.endsWith("-01") ? [{ i, name: dayMonth(parseDay(d.date)) }] : []));
  // The stretch of the line that belongs to the marked months.
  let band = $derived.by(() => {
    if (!marked) return null;
    const { from, to } = marked, first = days.findIndex(d => d.date.slice(0, 7) >= from), end = days.findLastIndex(d => d.date.slice(0, 7) <= to);
    return first >= 0 && end >= first ? { left: x(first), width: x(end) - x(first) } : null;
  });

  const title = (iso: string) => parseDay(iso).toLocaleDateString("es-MX", { weekday: "short", day: "numeric", month: "long", year: "numeric" });
  const moved = (i: number) => {
    const by = i > 0 ? days[i].netWorth - days[i - 1].netWorth : 0;
    return by ? `${money(by, true)} ese día` : "Sin cambios ese día";
  };
  function follow(e: PointerEvent & { currentTarget: HTMLElement }) {
    const box = e.currentTarget.getBoundingClientRect();
    at = Math.max(0, Math.min(last, Math.round(((e.clientX - box.left) / box.width) * last)));
  }
</script>

<!-- The range input gives the keyboard the same day-by-day reading as the pointer. -->
<div class="plot" role="group" aria-label="Patrimonio día a día; el detalle por mes está en la tabla"
  onpointermove={follow} onpointerdown={follow} onpointerleave={() => at = null}>
  {#if band}<span class="band" style="left:{band.left}%;width:{band.width}%"></span>{/if}
  <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><polyline points={line} /></svg>
  <input type="range" min="0" max={last} value={index ?? last} aria-label="Día"
    aria-valuetext={`${title(days[index ?? last].date)}: ${money(days[index ?? last].netWorth)}. ${moved(index ?? last)}`}
    onfocus={() => at ??= last} onblur={() => at = null} oninput={e => at = e.currentTarget.valueAsNumber} />
  {#if index !== null}
    {@const day = days[index]}
    <span class="hair" style="left:{x(index)}%"></span>
    <span class="dot" style="left:{x(index)}%;top:{y(day.netWorth)}%"></span>
    <div class="readout" class:before={index > last / 2} style="left:{x(index)}%" aria-hidden="true">
      <b class="num">{money(day.netWorth)}</b>
      <span>{title(day.date)}</span>
      <span>{moved(index)}</span>
    </div>
  {/if}
</div>
<div class="months" aria-hidden="true">{#each months as m (m.i)}<span style="left:{x(m.i)}%">{m.name}</span>{/each}</div>

<style>
  .plot { position: relative; height: 140px; border-radius: var(--r-control); cursor: crosshair; touch-action: pan-y; }
  .plot:has(input:focus-visible) { outline: 2px solid var(--brand); outline-offset: 4px; }
  .band { position: absolute; top: 0; bottom: 0; min-width: 4px; border-radius: var(--r-control); background: var(--brand-soft); }
  svg { position: relative; display: block; width: 100%; height: 100%; overflow: visible; }
  polyline { fill: none; stroke: var(--brand); stroke-width: 2; stroke-linejoin: round; vector-effect: non-scaling-stroke; }
  input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; pointer-events: none; }
  .hair, .dot, .readout { position: absolute; pointer-events: none; }
  .hair { top: 0; bottom: 0; width: 1px; background: var(--muted); opacity: .5; }
  .dot { width: 10px; height: 10px; margin: -5px 0 0 -5px; border-radius: 50%; background: var(--brand); box-shadow: 0 0 0 2px var(--surface); }
  .readout { top: 0; z-index: 1; display: grid; gap: 2px; margin-left: var(--space-3); padding: var(--space-2) var(--space-3); white-space: nowrap;
    font-size: var(--text-sm); color: var(--muted); background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-control); box-shadow: var(--shadow-float); }
  .readout.before { margin-left: calc(-1 * var(--space-3)); transform: translateX(-100%); }
  .readout b { font-size: var(--text-lg); color: var(--ink); }
  .months { position: relative; height: 16px; margin-top: var(--space-2); overflow: hidden; font-size: var(--text-sm); color: var(--muted); }
  .months span { position: absolute; }
</style>
