<script lang="ts">
  import * as api from "../lib/api";
  import { app, go } from "../lib/app.svelte";
  import { openCard, openDetail, openHelp, openInstallment } from "../lib/dialogs.svelte";
  import { showMenu } from "../lib/contextmenu";
  import { inDays, late, longDate, opens } from "../lib/details";
  import { advice, looksLikeCard, missingText, termsLine } from "../lib/debts";
  import { cardLabel } from "../lib/card-number";
  import { helpText } from "../lib/help";
  import { daysBetween, isoDay, money, parseDay } from "../lib/format";
  import { toast } from "../lib/undo.svelte";
  import { off, viewIs } from "../lib/views.svelte";
  import { removeInstallment } from "../lib/remove";
  import Icon from "../components/Icon.svelte";
  import AccountBadge from "../components/AccountBadge.svelte";
  import Kpi from "../components/Kpi.svelte";
  import Topbar from "../components/Topbar.svelte";

  let view = $state<api.DebtsView | null>(null);
  let error = $state("");
  $effect(() => { void app.version; api.debts().then(v => { view = v; error = ""; }).catch(e => error = String(e)); });
  let tips = $derived(view ? advice(view.debts) : []);
  let cards = $derived(view?.debts.filter(d => d.isCard) ?? []);
  let others = $derived(view?.debts.filter(d => !d.isCard) ?? []);
  let withStatement = $derived(cards.some(d => d.statement !== null));
  let toPay = $derived(cards.reduce((s, d) => s + (d.toAvoidInterest ?? 0), 0));
  let hasPlans = $derived(cards.some(d => d.installments.some(p => p.left > 0)));
  const look = (id: number) => app.accounts.find(a => a.id === id) ?? { offBudget: false, icon: "card", color: null, image: null };
  const sum = (list: api.DebtView[]) => list.reduce((s, d) => s + d.debt, 0);
  const date = (iso: string) => parseDay(iso).toLocaleDateString("es-MX", { day: "numeric", month: "short" });

  function show(d: api.DebtView, p: api.InstallmentView) {
    const i = p.installment;
    openDetail({ name: i.name, mark: { icon: "cal" }, cents: p.remaining, chip: p.left ? { text: `Faltan ${p.left} de ${i.months}` } : { text: "Pagada", tone: "ok" }, facts: [
      ["Pagas al mes", money(p.monthly)], ["Costó", money(i.total)], ["Tarjeta", d.name], ["Compraste el", longDate(i.startDate, app.today)],
      ["Intereses", i.annualRate ? `${i.annualRate / 100}% anual` : "Sin intereses"],
    ], actions: [{ label: "Editar", icon: "edit", run: () => openInstallment(d.accountId, i) }] });
  }
  const remove = (p: api.Installment) => removeInstallment(p.id).catch(e => toast(String(e)));
</script>

{#snippet group(title: string, total: number)}
  <div class="group"><h2>{title}</h2><span class="num muted">{money(total)}</span></div>
{/snippet}

{#snippet payer(d: api.DebtView)}
  {#if d.debt > 0}<p class="payer">{#if d.help}{helpText(d.help, d.mine)}{" · "}{/if}<button class="link" type="button" aria-label="Quién paga {d.name}" onclick={() => openHelp({ target: { kind: "account", id: d.accountId }, name: d.name, total: d.debt, help: d.help })}>{d.help ? "Cambiar" : "¿Alguien te ayuda a pagarla?"}</button></p>{/if}
{/snippet}

<Topbar title="Deudas" sub="Todo lo que debes, en un lugar">
  {#snippet actions()}<button class="btn ghost" onclick={() => go("tarjetas")}><Icon name="card" />Ver tarjetas</button><button class="btn primary" onclick={() => openCard()}><Icon name="plus" />Agregar tarjeta</button>{/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if view}
  <section class="kpis" hidden={off("totales")}>
    <Kpi tone="bad" label="Debes en total" cents={view.total} note="{view.debts.length} deuda{view.debts.length === 1 ? '' : 's'}{view.mine === view.total ? '' : ` · a ti te tocan ${money(view.mine)}`}" />
    {#if withStatement}<Kpi tone="warn" label="Para no pagar intereses" cents={toPay} note="Suma de este corte" />
    {:else}<Kpi tone="warn" label="Para no pagar intereses" value="—" note="Agrega el día de corte de una tarjeta para verlo" />{/if}
    {#if hasPlans}<Kpi label="Mensualidades a meses" cents={view.monthlyInstallments} />
    {:else}<Kpi label="Mensualidades a meses" value="—" note="Sin compras a meses" />{/if}
  </section>

  {#if tips.length}
    <article class="card" hidden={off("consejos")}>
      <div class="card-h"><h2>Qué te recomiendo</h2></div>
      <ul class="tips">
        {#each tips as t, i (i)}
          <li class={t.tone}><Icon name={t.tone === "ok" ? "check" : "alert"} />
            <div><p>{t.text}</p>
              {#if t.compare}{@const c = t.compare}{@const scale = 100 / (c.full + c.interest)}
                <dl class="compare">
                  <div><dt>Pagas todo</dt>
                    <dd class="track" aria-hidden="true"><span class="paid" style="width:{c.full * scale}%"></span></dd>
                    <dd class="cost"><b class="num">{money(0)}</b> de intereses</dd></div>
                  <div><dt>{c.minimum ? "Solo el mínimo" : "No pagas más"}</dt>
                    <dd class="track" aria-hidden="true"><span class="paid" style="width:{c.minimum * scale}%"></span><span class="left" style="width:{c.left * scale}%"></span><span class="interest" style="width:{c.interest * scale}%"></span></dd>
                    <dd class="cost"><b class="num neg">~{money(c.interest)}</b> de intereses</dd></div>
                </dl>
                <p class="key"><span><i class="paid"></i>Pagas {c.minimum ? money(c.minimum) : "nada"}</span><span><i class="left"></i>Sigues debiendo {money(c.left)}</span><span><i class="interest"></i>Intereses</span></p>
              {/if}</div></li>
        {/each}
      </ul>
    </article>
  {/if}

  {#if !view.debts.length}
    <article class="card"><p class="muted">No tienes deudas. Si tienes una tarjeta de crédito, agrégala para llevar su límite, cortes y compras a meses.</p></article>
  {/if}

  {#if viewIs("tabla") && view.debts.length}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (a scrollable region must be keyboard-focusable to scroll) -->
    <div class="table-wrap" tabindex="0" role="region" aria-label="Comparar deudas">
      <table class="debts">
        <thead><tr><th>Deuda</th><th class="r">Debes</th><th class="r">Límite</th><th class="r">Usado</th><th class="r">Sin intereses paga</th><th class="r">Mínimo</th><th>Pagar antes del</th><th><span class="sr">Acciones</span></th></tr></thead>
        <tbody>
          {#each [...cards, ...(off("otras") ? [] : others)].sort((a, b) => b.debt - a.debt) as d (d.accountId)}
            <tr>
              <td><button class="name" onclick={() => go(`cuenta-${d.accountId}`)}><AccountBadge account={look(d.accountId)} size={22} />{cardLabel(d.name, d.terms?.lastFour)}</button></td>
              <td class="r amt">{money(d.debt)}</td>
              <td class="r amt">{d.terms?.creditLimit ? money(d.terms.creditLimit) : "–"}</td>
              <td class="r amt">{d.utilization !== null && d.terms?.creditLimit ? `${Math.round(d.utilization * 100)}%` : "–"}</td>
              <td class="r amt">{d.toAvoidInterest !== null ? money(d.toAvoidInterest) : "–"}</td>
              <td class="r amt">{d.minimum !== null ? money(d.minimum) : "–"}</td>
              <td>{#if d.dueDate}<span class="chip" class:bad={d.overdue}>{date(d.dueDate)}</span>{:else}–{/if}</td>
              <td class="r"><button class="btn icon sm ghost" title="Tasa, corte, pago y límite" aria-label="Datos de {d.name}" onclick={() => openCard(d)}><Icon name="edit" /></button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if cards.length}
    {@render group("Tarjetas de crédito", sum(cards))}
    <div class="layout cards">
    {#each cards as d (d.accountId)}
      {@const pct = Math.min(100, Math.round((d.utilization ?? 0) * 100))}
      {@const displayName = cardLabel(d.name, d.terms?.lastFour)}
      <article class="card debt">
        <header class="debt-h">
          <button class="name" onclick={() => go(`cuenta-${d.accountId}`)}><AccountBadge account={look(d.accountId)} size={26} />{displayName}</button>
          {#if d.overdue}<span class="chip bad">Vencido · {date(d.dueDate!)}</span>
          {:else if d.dueDate && (d.toAvoidInterest ?? 0) > 0}<span class="chip warn">Pagar antes del {date(d.dueDate)}</span>
          {:else if d.dueDate}<span class="chip ok">Próximo pago {date(d.dueDate)}</span>{/if}
          <button class="btn sm ghost" aria-label="Datos de {displayName}" title="Tasa, corte, pago y límite" onclick={() => openCard(d)}><Icon name="edit" />Datos</button>
        </header>
        {#if d.statement === null && termsLine(d.terms)}<p class="terms"><button class="link" title="Editar datos de la tarjeta" onclick={() => openCard(d)}>{termsLine(d.terms)}</button></p>{/if}
        <div class="owed">
          <div><span class="muted">Debes</span> <b class="num">{money(d.debt)}</b></div>
          {#if d.terms?.creditLimit}<span class="muted num">de {money(d.terms.creditLimit)} de límite</span>{/if}
        </div>
        {@render payer(d)}
        {#if d.terms?.creditLimit}
          <div class="bar" role="img" aria-label="Usas {pct}% del límite"><span style="width:{pct}%;--c:{pct > 30 ? 'var(--warn)' : 'var(--brand)'}"></span></div>
          <p class="muted small">{pct}% usado · disponible {money(d.available ?? 0)}</p>
        {/if}
        {#if d.statement !== null}
          {@const from = parseDay(d.lastCut!)}{@const span = daysBetween(from, parseDay(d.nextCut!))}
          {@const at = (iso: string) => Math.max(0, Math.min(100, daysBetween(from, parseDay(iso)) / span * 100))}
          {@const toDue = d.dueDate ? daysBetween(app.today, parseDay(d.dueDate)) : null}
          {#if !(d.toAvoidInterest ?? 0)}<p class="covered"><Icon name="check" />Este corte ya está cubierto: no te cobrarán intereses.</p>{/if}
          <div class="cycle">
            {#if d.dueDate && d.dueDate <= d.nextCut!}<p class="due" class:neg={d.overdue} style="left:clamp(5.5rem, {at(d.dueDate)}%, calc(100% - 5.5rem))">Pago {date(d.dueDate)} · {toDue! < 0 ? late(-toDue!).toLowerCase() : inDays(toDue!)}</p>{/if}
            <div class="line"><span style="width:{at(isoDay(app.today))}%"></span>{#if d.dueDate && d.dueDate <= d.nextCut!}<i class:late={d.overdue} style="left:{at(d.dueDate)}%"></i>{/if}</div>
            <p class="ends"><span>Corte {date(d.lastCut!)}</span><span>Siguiente corte {date(d.nextCut!)}</span></p>
          </div>
          <dl class="facts">
            <div><dt>Para no generar intereses</dt><dd class="num">{money(d.toAvoidInterest ?? 0)}</dd></div>
            {#if d.minimum !== null}<div><dt>Pago mínimo</dt><dd class="num">{money(d.minimum)}</dd></div>{/if}
            <div><dt>Saldo al corte</dt><dd class="num">{money(d.statement)}</dd></div>
            {#if d.terms?.annualRate}<div><dt>Tasa anual</dt><dd class="num">{d.terms.annualRate / 100}%</dd></div>{/if}
          </dl>
        {/if}
        {#if d.missing.length}
          <p class="note">Agrega {missingText(d)} y la app te dirá cuánto pagar y cómo evitar intereses. <button class="link" onclick={() => openCard(d)}>Completar datos</button></p>
        {/if}
        <div class="plans">
          <div class="plans-h"><h3>Compras a meses</h3><button class="btn sm ghost" onclick={() => openInstallment(d.accountId)}><Icon name="plus" />Agregar</button></div>
          {#each d.installments as p (p.installment.id)}
            <div class="row" role="group" aria-label={p.installment.name} use:opens={() => show(d, p)} oncontextmenu={e => showMenu(e, [["Editar…", () => openInstallment(d.accountId, p.installment)], null, ["Eliminar", () => remove(p.installment)]])}>
              <div class="grow"><p class="title"><button class="edit-name" title="Ver la compra a meses" aria-haspopup="dialog">{p.installment.name}</button></p>
                <p class="meta">{money(p.monthly)} al mes · {p.left ? `faltan ${p.left} de ${p.installment.months}` : "pagada"}{p.installment.annualRate ? ` · ${p.installment.annualRate / 100}% anual` : " · sin intereses"}</p>
                <div class="bar" style="margin-top:6px"><span style="width:{p.billed / p.installment.months * 100}%"></span></div></div>
              <b class="num">{money(p.remaining)}</b>
              <button class="btn icon sm ghost" aria-label="Editar {p.installment.name}" onclick={() => openInstallment(d.accountId, p.installment)}><Icon name="edit" /></button>
              <button class="btn icon sm ghost" aria-label="Quitar {p.installment.name}" onclick={() => remove(p.installment)}><Icon name="trash" /></button>
            </div>
          {:else}<p class="muted small">¿Compraste algo a meses? Agrégalo y la app lo descuenta del pago de cada corte.</p>{/each}
        </div>
      </article>
    {/each}
    </div>
  {/if}

  {#if others.length && !off("otras") && !viewIs("tabla")}
    {@render group("Otras deudas", sum(others))}
    <article class="card">
      <div class="list">
        {#each others as d (d.accountId)}
          {@const card = looksLikeCard(d.name)}
          <div class="row">
            <AccountBadge account={look(d.accountId)} size={34} />
            <div class="grow"><button class="name" onclick={() => go(`cuenta-${d.accountId}`)}>{d.name}</button>
              <p class="meta">{card ? "Parece tarjeta de crédito" : "Saldo negativo"}</p>{@render payer(d)}</div>
            <b class="num neg">{money(-d.debt)}</b>
            {#if card}<button class="btn sm" onclick={() => openCard(d)}>Configurar tarjeta</button>
            {:else}<button class="btn sm ghost" onclick={() => openCard(d)}>¿Es tarjeta?</button>{/if}
          </div>
        {/each}
      </div>
    </article>
  {/if}
{/if}

<style>
  .payer { margin: 0; font-size: var(--text-md); color: var(--muted); }
  .tips { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  .tips { gap: var(--space-4); }
  .tips li { display: grid; grid-template-columns: 18px minmax(0, 1fr); gap: var(--space-3); line-height: 1.45; }
  .tips li > :global(svg) { color: var(--muted); }
  .tips li.bad > :global(svg) { color: var(--expense); }
  .tips li.warn > :global(svg) { color: var(--warn); }
  .compare { display: grid; gap: var(--space-2); margin: var(--space-3) 0 0; }
  .compare div { display: grid; grid-template-columns: 7.5rem minmax(0, 1fr) 12rem; align-items: center; gap: var(--space-3); }
  .compare dd { margin: 0; }
  .track { display: flex; gap: 2px; height: 14px; }
  .track span { border-radius: 2px; }
  .cost { text-align: right; color: var(--muted); }
  .cost .num:not(.neg) { color: var(--ink); }
  .paid { background: var(--ink); }
  .left { background: color-mix(in srgb, var(--muted) 35%, transparent); }
  .interest { background: var(--expense); }
  .key { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-4); margin-top: var(--space-2); color: var(--muted); font-size: var(--text-sm); }
  .key span { display: inline-flex; align-items: center; gap: 6px; }
  .key i { width: 8px; height: 8px; border-radius: 2px; }
  @media (max-width: 760px) { .compare div { grid-template-columns: minmax(0, 1fr) auto; } .compare .track { grid-column: 1 / -1; grid-row: 2; } }
  .group { display: flex; justify-content: space-between; align-items: baseline; margin: 8px 4px -4px; }
  .group h2 { font-size: var(--text-md); color: var(--muted); margin: 0; }
  .name { all: unset; cursor: pointer; display: inline-flex; align-items: center; gap: 8px; font-weight: 600; }
  .name:hover { color: var(--brand); }
  .name:focus-visible { outline: 2px solid var(--brand); outline-offset: 2px; border-radius: var(--r-control); }
  .debts :is(th, td) { white-space: nowrap; }
  :global([data-view="cuadros"]) .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, max(var(--tile), 300px)), 1fr)); gap: var(--space-4); align-items: start; }
  :global([data-view="cuadros"]) .debt-h { flex-wrap: wrap; }
  :global([data-view="cuadros"]) .plans .row { flex-wrap: wrap; }
  :global([data-view="cuadros"]) .plans .row .grow { flex: 1 1 100%; }
  .debt { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; }
  .debt-h { display: flex; align-items: center; gap: 10px; }
  .debt-h .name { font-size: var(--text-lg); margin-right: auto; }
  .terms { margin: var(--space-1) 0 0; font-size: var(--text-sm); }
  .terms .link { text-align: left; color: var(--muted); font-family: var(--font-mono); }
  .owed { display: flex; justify-content: space-between; align-items: baseline; gap: 10px; flex-wrap: wrap; }
  .owed b { font-size: var(--text-xl); }
  .small { font-size: var(--text-md); margin: 0; }
  .covered { display: flex; align-items: center; gap: 6px; }
  .covered :global(svg) { color: var(--income); }
  .cycle { margin-top: var(--space-2); font-size: var(--text-sm); color: var(--muted); }
  .due { position: relative; width: max-content; transform: translateX(-50%); color: var(--ink); font-weight: 600; }
  .due.neg { color: var(--expense); }
  .line { position: relative; height: 2px; margin: var(--space-2) 0; background: var(--border); }
  .line span { display: block; height: 100%; background: var(--muted); }
  .line i { position: absolute; top: -4px; width: 2px; height: 10px; background: var(--ink); }
  .line i.late { background: var(--expense); }
  .ends { display: flex; justify-content: space-between; }
  .facts { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: var(--space-3) var(--space-4); margin: var(--space-1) 0; }
  .facts dt { color: var(--muted); font-size: var(--text-sm); }
  .facts dd { margin: 2px 0 0; font-size: var(--text-lg); }
  .note { margin: 0; color: var(--muted); font-size: var(--text-md); }
  .plans { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; border-top: 1px solid var(--border); padding-top: 10px; }
  .plans-h { display: flex; justify-content: space-between; align-items: center; }
  .plans h3 { font-size: var(--text-md); margin: 0; }
</style>
