<script lang="ts">
  import * as api from "../lib/api";
  import { app, refresh } from "../lib/app.svelte";
  import { isoDay, money, parseDay } from "../lib/format";
  import { parseCents } from "../lib/quick-parse";
  import DatePicker from "./DatePicker.svelte";

  let { accountId, kind }: { accountId: number; kind: "loan" | "investment" } = $props();

  let data = $state<api.Assets>({ loans: [], investments: [] });
  let extra = $state(""), editing = $state(false), error = $state("");
  let principal = $state(""), rate = $state(""), payment = $state(""), term = $state(""), start = $state("");
  let value = $state(""), valueDate = $state(isoDay(app.today));

  let extraCents = $derived(parseCents(extra) ?? 0);
  // Reloads when the account, the extra payment or the movements (through its balance) change.
  $effect(() => {
    app.accounts.find(a => a.id === accountId)?.balance;
    api.assets(Math.max(extraCents, 0)).then(a => data = a).catch(e => error = String(e));
  });
  let plain = $state<api.Loan | null>(null);
  $effect(() => { data; api.assets(0).then(a => plain = a.loans.find(l => l.accountId === accountId) ?? null).catch(() => {}); });
  let loan = $derived(data.loans.find(l => l.accountId === accountId));
  let fund = $derived(data.investments.find(i => i.accountId === accountId));

  const month = (iso: string) => parseDay(iso).toLocaleDateString("es-MX", { month: "long", year: "numeric" });
  async function reload() { await refresh(); data = await api.assets(Math.max(extraCents, 0)); }
  async function run(work: () => Promise<unknown>) {
    error = "";
    try { await work(); await reload(); return true; } catch (e) { error = String(e); return false; }
  }

  function edit() {
    const t = loan?.terms;
    principal = t ? (t.principal / 100).toFixed(2) : ""; rate = t ? String(t.annualRate / 100) : "";
    payment = t ? (t.monthlyPayment / 100).toFixed(2) : ""; term = t?.termMonths ? String(t.termMonths) : "";
    start = t?.startDate ?? isoDay(app.today); error = ""; editing = true;
  }
  async function saveLoan(e: SubmitEvent) {
    e.preventDefault();
    const amount = parseCents(principal), monthly = parseCents(payment), percent = Number(rate.replace(",", ".") || 0);
    if (!amount || !monthly || !Number.isFinite(percent)) { error = "Escribe el monto original, la mensualidad y la tasa anual."; return; }
    const terms = { principal: amount, monthlyPayment: monthly, annualRate: Math.round(percent * 100), termMonths: Number(term) || null, startDate: start };
    if (await run(() => api.setLoan(accountId, terms))) editing = false;
  }
  async function saveValue(e: SubmitEvent) {
    e.preventDefault();
    const cents = parseCents(value);
    if (cents === null || cents < 0) { error = "Escribe cuánto vale hoy."; return; }
    if (await run(() => api.setInvestmentValue(accountId, valueDate, cents))) value = "";
  }

  let line = $derived.by(() => {
    const points = fund?.history ?? [];
    if (points.length < 2) return "";
    const values = points.map(p => p.value), low = Math.min(...values), span = Math.max(...values) - low || 1;
    return points.map((p, i) => `${(i / (points.length - 1)) * 300},${58 - ((p.value - low) / span) * 56}`).join(" ");
  });
</script>

<article class="card">
  {#if kind === "loan"}
    <div class="card-h"><h2>Préstamo</h2>{#if !editing}<button class="link" onclick={edit}>{loan ? "Editar datos" : "Agregar datos"}</button>{/if}</div>
    {#if editing}
      <form onsubmit={saveLoan} novalidate class="grid">
        <label class="field">Monto original<input class="input num" bind:value={principal} inputmode="decimal" /></label>
        <label class="field">Tasa anual %<input class="input num" bind:value={rate} inputmode="decimal" /></label>
        <label class="field">Mensualidad<input class="input num" bind:value={payment} inputmode="decimal" /></label>
        <label class="field">Plazo en meses<input class="input num" bind:value={term} inputmode="numeric" /></label>
        <div class="field">Inicio<DatePicker bind:value={start} label="Inicio" /></div>
        <div class="actions">
          {#if loan}<button class="btn ghost" type="button" onclick={() => run(() => api.setLoan(accountId, null)).then(ok => editing = !ok)}>Quitar</button>{/if}
          <button class="btn" type="button" onclick={() => editing = false}>Cancelar</button>
          <button class="btn primary">Guardar</button>
        </div>
      </form>
    {:else if loan}
      <div class="bar" role="progressbar" aria-label="Pagado" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(loan.paid / loan.terms.principal * 100)}><span style="width:{Math.min(loan.paid / loan.terms.principal * 100, 100)}%"></span></div>
      <dl class="grid">
        <div><dt>Pagado</dt><dd class="num">{money(loan.paid)} de {money(loan.terms.principal)}</dd></div>
        <div><dt>Debes</dt><dd class="num">{money(loan.owed)}</dd></div>
        <div><dt>Tasa · mensualidad</dt><dd class="num">{loan.terms.annualRate / 100}% · {money(loan.terms.monthlyPayment)}</dd></div>
        <div><dt>Terminas</dt><dd>{loan.payoff ? `${month(loan.payoff.endDate)} (${loan.payoff.months} meses)` : "La mensualidad no cubre el interés"}</dd></div>
        {#if loan.payoff}<div><dt>Interés que falta</dt><dd class="num">{money(loan.payoff.interest)}</dd></div>{/if}
      </dl>
      <label class="field extra">Si abonas de más cada mes<input class="input num" bind:value={extra} inputmode="decimal" placeholder="500" /></label>
      {#if extraCents > 0 && loan.payoff && plain?.payoff}
        <p class="hint" role="status">Terminas {plain.payoff.months - loan.payoff.months} meses antes y ahorras {money(plain.payoff.interest - loan.payoff.interest)} de interés.</p>
      {/if}
    {:else}
      <p class="hint">Agrega el monto, la tasa y la mensualidad para ver cuánto llevas y cuándo terminas. Cada pago es una transferencia hacia esta cuenta.</p>
    {/if}
  {:else if fund}
    <div class="card-h"><h2>Inversión</h2></div>
    <dl class="grid">
      <div><dt>Aportado</dt><dd class="num">{money(fund.contributed)}</dd></div>
      <div><dt>Valor actual</dt><dd class="num">{money(fund.value)}</dd></div>
      <div><dt>Ganancia</dt><dd class="num" class:pos={fund.gain > 0}>{money(fund.gain, true)}{fund.contributed > 0 ? ` (${(fund.gain / fund.contributed * 100).toFixed(1)}%)` : ""}</dd></div>
    </dl>
    {#if line}<svg viewBox="0 0 300 60" preserveAspectRatio="none" role="img" aria-label="Historial de valor"><polyline points={line} /></svg>{/if}
    <form onsubmit={saveValue} novalidate class="grid">
      <label class="field">¿Cuánto vale?<input class="input num" bind:value={value} inputmode="decimal" /></label>
      <div class="field">Fecha<DatePicker bind:value={valueDate} label="Fecha del valor" /></div>
      <div class="actions"><button class="btn">Registrar valor</button></div>
    </form>
    {#if fund.history.length}
      <ul class="list">{#each fund.history.toReversed().slice(0, 5) as p (p.date)}
        <li class="row"><span class="grow meta">{parseDay(p.date).toLocaleDateString("es-MX", { day: "numeric", month: "short", year: "numeric" })}</span><span class="num">{money(p.value)}</span>
          <button class="btn sm ghost" onclick={() => run(() => api.setInvestmentValue(accountId, p.date, null))}>Quitar</button></li>
      {/each}</ul>
    {/if}
  {/if}
  {#if error}<p class="err" role="alert">{error}</p>{/if}
</article>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: var(--space-3); margin-top: var(--space-3); align-items: end; }
  dt { font-size: var(--text-sm); color: var(--muted); }
  dd { font-weight: 600; margin: 0; }
  .actions { display: flex; gap: var(--space-2); justify-content: flex-end; grid-column: 1 / -1; }
  .extra { max-width: 240px; margin-top: var(--space-3); }
  .list { margin-top: var(--space-3); padding: 0; }
  svg { width: 100%; height: 60px; margin-top: var(--space-3); }
  polyline { fill: none; stroke: var(--brand); stroke-width: 2; vector-effect: non-scaling-stroke; }
</style>
