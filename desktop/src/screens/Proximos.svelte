<script lang="ts">
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { openHelp, openSchedule } from "../lib/dialogs.svelte";
  import { showMenu } from "../lib/contextmenu";
  import { daysBetween, dayMonth, dayNumber, money, monthKey, parseDay } from "../lib/format";
  import { opens, showSchedule, showUpcoming } from "../lib/details";
  import { openPayment, pay } from "../lib/payments.svelte";
  import { asksSource } from "../lib/payments";
  import { helpText, myPart } from "../lib/help";
  import { remember, toast } from "../lib/undo.svelte";
  import { off } from "../lib/views.svelte";
  import { removeSchedule } from "../lib/remove";
  import Icon from "../components/Icon.svelte";
  import Merchant from "../components/Merchant.svelte";
  import { markOf } from "../lib/marks";
  import Kpi from "../components/Kpi.svelte";
  import Topbar from "../components/Topbar.svelte";

  let items = $state<api.UpcomingItem[]>([]);
  let schedules = $state<api.ScheduleView[]>([]);
  let error = $state("");
  let busy = $state(false);

  $effect(() => {
    void app.version;
    Promise.all([api.upcoming(), api.schedules()]).then(([u, s]) => { items = u; schedules = s; error = ""; }).catch(e => error = String(e));
  });

  const days = (u: api.UpcomingItem) => daysBetween(app.today, parseDay(u.date));
  let overdue = $derived(items.filter(u => u.overdue));
  let week = $derived(items.filter(u => !u.overdue && days(u) <= 7));
  let later = $derived(items.filter(u => !u.overdue && days(u) > 7));
  // Only the earliest occurrence of a schedule can be registered or skipped: those act on "the next one".
  let actionable = $derived.by(() => { const seen = new Set<number>(); return new Set(items.filter(u => !seen.has(u.scheduleId) && seen.add(u.scheduleId)).map(u => `${u.scheduleId}:${u.date}`)); });
  const sum = (list: api.UpcomingItem[]) => list.reduce((s, u) => s + u.mine, 0);
  let total = $derived(app.accounts.filter(a => !a.closed).reduce((s, a) => s + a.balance, 0));
  let endOfMonth = $derived(total + sum(items.filter(u => monthKey(parseDay(u.date)) === monthKey(app.today))));

  const scrollTo = (id: string) => document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
  async function act(label: string, run: () => Promise<() => Promise<unknown>>) {
    if (busy) return;
    busy = true;
    try { const revert = await run(); remember(label, () => revert().then(refresh)); await refresh(); }
    catch (e) { toast(String(e)); } finally { busy = false; }
  }
  function openUpcoming(u: api.UpcomingItem) {
    if (u.familyMemberId !== undefined) {
      go(`familia?familiar=${u.familyMemberId}`);
      return;
    }
    const view = schedules.find(v => v.schedule.id === u.scheduleId);
    if (view) openSchedule(view);
  }

  async function register(u: api.UpcomingItem) {
    if (asksSource(u)) return openPayment(u);
    if (busy) return;
    busy = true;
    try { await pay(u, { occurrence: u.date }); } catch (e) { toast(String(e)); } finally { busy = false; }
  }
  const editLabel = (u: api.UpcomingItem) => u.familyMemberId === undefined ? "Editar" : "Ver en Familia";
  const show = (u: api.UpcomingItem, canAct: boolean) => showUpcoming(u, schedules.find(v => v.schedule.id === u.scheduleId), app.today, [
    { label: editLabel(u), icon: "edit", run: () => openUpcoming(u) },
    ...(canAct ? [{ label: "Registrar", icon: "check", primary: true, run: () => register(u) }] : []),
  ]);
  const skip = (u: api.UpcomingItem) => act(`Saltaste ${u.name} del ${dayNumber(parseDay(u.date))} ${dayMonth(parseDay(u.date))}`, async () => {
    const before = await api.skipSchedule(u.scheduleId);
    return () => api.restoreSchedule(before);
  });
  const remove = (v: api.ScheduleView) => removeSchedule(v.schedule.id).catch(e => toast(String(e)));
</script>

{#snippet row(u: api.UpcomingItem)}
  {@const d = parseDay(u.date)}{@const n = days(u)}{@const canAct = actionable.has(`${u.scheduleId}:${u.date}`)}
  <div class="row" role="group" aria-label={u.name} use:opens={() => show(u, canAct)} oncontextmenu={e => showMenu(e, [
    canAct && ["Registrar", () => register(u)],
    canAct && ["Saltar esta vez", () => skip(u)],
    canAct && null,
    u.amount < 0 && u.familyMemberId === undefined && ["Quién lo paga…", () => openHelp({ target: { kind: "schedule", id: u.scheduleId }, name: u.name, total: -u.amount, help: u.help })],
    [u.familyMemberId === undefined ? "Editar pago programado…" : "Ver en Familia", () => openUpcoming(u)],
    u.accountId !== null && [`Abrir ${u.account ?? "la cuenta"}`, () => go(`cuenta-${u.accountId}`)],
  ])}>
    <div class="date" class:over={u.overdue}><b>{dayNumber(d)}</b><small>{dayMonth(d)}</small></div>
    <div class="grow">
      <p class="title"><button class="edit-name" title="Ver el pago" aria-haspopup="dialog">{u.name}</button></p>
      <p class="meta">{#if u.help}{helpText(u.help, -u.mine)}{" · "}{/if}{#if u.accountId !== null}<button class="text-link" title="Abrir la cuenta" onclick={() => go(`cuenta-${u.accountId}`)}>{u.account}</button>{:else}Sin cuenta{/if} · {#if u.overdue}<span class="chip bad">Vencido hace {-n} d</span>{:else if n === 0}<span class="chip warn">Hoy</span>{:else}en {n} días{/if}{#if u.autoPost}{" · se registra solo"}{/if}</p>
    </div>
    <div class="sum" style="display:grid;justify-items:end;gap:2px">
      <b class="num" class:pos={u.amount > 0} class:muted={!u.mine}>{money(u.mine || u.amount, true)}</b>
      {#if u.projectedBalance !== null}<small class="muted num" class:neg={u.projectedBalance < 0}>Saldo: {money(u.projectedBalance)}</small>{/if}
    </div>
    {#if canAct}
      <button class="btn sm" disabled={busy} onclick={() => register(u)}><Icon name="check" />Registrar</button>
      <button class="btn sm ghost" disabled={busy} onclick={() => skip(u)}>Saltar</button>
    {:else}<span class="muted" style="font-size: var(--text-sm);width:150px;text-align:right">Después del anterior</span>{/if}
    <button class="btn icon sm ghost" title={editLabel(u)} aria-label="{editLabel(u)}: {u.name}" onclick={() => openUpcoming(u)}><Icon name="edit" /></button>
  </div>
{/snippet}

{#snippet section(title: string, list: api.UpcomingItem[], empty: string)}
  <article class="card" id={title.toLowerCase().replace(/\s+/g, "-")}>
    <div class="card-h"><h2>{title}</h2><span class="chip">{list.length}</span></div>
    {#if list.length}<div class="list">{#each list as u (u.scheduleId + u.date)}{@render row(u)}{/each}</div>{:else}<p class="muted">{empty}</p>{/if}
  </article>
{/snippet}

<Topbar title="Próximos pagos" sub="Anticipa tus compromisos">
  {#snippet actions()}<button class="btn primary" onclick={() => openSchedule()}><Icon name="plus" />Programar pago</button>{/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
<section class="kpis" hidden={off("totales")}>
  <Kpi tone="bad" label="Vencido" cents={-sum(overdue.filter(u => u.amount < 0))} note="{overdue.length} pago{overdue.length === 1 ? '' : 's'}"
    onclick={overdue.length ? () => scrollTo("vencidos") : undefined} hint="Ver los pagos vencidos" />
  <Kpi tone="warn" label="Por pagar en 30 días" cents={-sum(items.filter(u => u.amount < 0))} onclick={() => scrollTo("esta-semana")} hint="Ver lo que viene" />
  <Kpi tone="ok" label="Saldo proyectado a fin de mes" cents={endOfMonth} />
</section>
<div class="layout">
  {#if overdue.length}{@render section("Vencidos", overdue, "")}{/if}
  {@render section("Esta semana", week, "Nada esta semana.")}
  {@render section("Más adelante", later, "Nada más en los próximos 30 días.")}
</div>

<article class="card" hidden={off("programados")}>
  <div class="card-h"><h2>Pagos programados</h2>{#if app.settings?.enabled}<span class="chip brand"><Icon name="bell" />Te pregunto desde {app.settings.days} días antes</span>{/if}</div>
  <div class="list">
    {#each schedules as v (v.schedule.id)}
      <div class="row" role="group" aria-label={v.schedule.name} use:opens={() => showSchedule(v, app.today)} oncontextmenu={e => showMenu(e, [["Editar…", () => openSchedule(v)], null, ["Eliminar", () => remove(v)]])}>
        <Merchant mark={markOf({ name: v.schedule.name, fallback: "repeat" })} />
        <div class="grow"><p class="title"><button class="edit-name" title="Ver el pago programado" aria-haspopup="dialog">{v.schedule.name}</button></p><p class="meta">{v.label}{#if v.help}{" · "}{helpText(v.help, myPart(-v.schedule.amount, v.help))}{/if}{#if v.account && v.schedule.accountId !== null}{" · "}<button class="text-link" title="Abrir la cuenta" onclick={() => go(`cuenta-${v.schedule.accountId}`)}>{v.account}</button>{/if}</p></div>
        <b class="num" class:pos={v.schedule.amount > 0}>{money(v.schedule.amount, true)}</b>
        <button class="btn icon sm ghost" aria-label="Editar {v.schedule.name}" onclick={() => openSchedule(v)}><Icon name="edit" /></button>
        <button class="btn icon sm ghost" aria-label="Eliminar {v.schedule.name}" disabled={busy} onclick={() => remove(v)}><Icon name="trash" /></button>
      </div>
    {:else}<p class="muted">Aún no programas pagos. Algo que debes pagar una sola vez, la renta, servicios o tu sueldo son buenos candidatos.</p>{/each}
  </div>
</article>
