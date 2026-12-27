<script lang="ts">
  import * as api from "../lib/api";
  import { app, refresh } from "../lib/app.svelte";
  import { dueChip, every, inDays, late, longDate, opens, recording, repeats } from "../lib/details";
  import { openDetail, openSchedule } from "../lib/dialogs.svelte";
  import { dayMonth, daysBetween, money, parseDay } from "../lib/format";
  import { openPayment, pay, rememberPosted } from "../lib/payments.svelte";
  import { toast } from "../lib/undo.svelte";
  import { off, viewIs } from "../lib/views.svelte";
  import { showMenu } from "../lib/contextmenu";
  import { removeSchedule } from "../lib/remove";
  import FamilySubscriptionDialog from "../components/FamilySubscriptionDialog.svelte";
  import { asksSource } from "../lib/payments";
  import Icon from "../components/Icon.svelte";
  import Merchant from "../components/Merchant.svelte";
  import { markOf } from "../lib/marks";
  import Kpi from "../components/Kpi.svelte";
  import Topbar from "../components/Topbar.svelte";

  let list = $state<api.Subscription[] | null>(null);
  let views = $state<api.ScheduleView[]>([]);
  let upcoming = $state<api.UpcomingItem[]>([]);
  let family = $state<{ memberId: number; subscription: api.FamilySubscription; cards: api.FamilyCard[]; removing?: boolean } | null>(null);
  let error = $state("");
  let busy = $state(false);
  $effect(() => {
    void app.version;
    Promise.all([api.subscriptions(), api.schedules(), api.upcoming()]).then(([s, v, u]) => { list = s; views = v; upcoming = u; error = ""; }).catch(e => error = String(e));
  });
  const sum = (of: api.Subscription[], value: (s: api.Subscription) => number) => of.reduce((t, s) => t + value(s), 0);
  const left = (s: api.Subscription) => s.nextDate ? daysBetween(app.today, parseDay(s.nextDate)) : Infinity;
  let byCost = $derived(viewIs("costo"));
  let sorted = $derived((list ?? []).toSorted((a, b) => byCost ? b.monthly - a.monthly : (a.nextDate ?? "9").localeCompare(b.nextDate ?? "9")));
  // Family cards pay their own charges: they are listed, not added to your totals.
  let mine = $derived(sorted.filter(s => s.mine));
  let theirs = $derived(sorted.filter(s => !s.mine));
  let covered = $derived(sum(list ?? [], s => s.coveredMonthly));
  let raised = $derived((list ?? []).filter(s => s.previous !== null && s.amount > s.previous).length);
  let next = $derived(mine.filter(s => s.nextDate && left(s) >= 0).sort((a, b) => left(a) - left(b))[0]);

  const day = (iso: string) => { const d = parseDay(iso); return `${d.getDate()} ${dayMonth(d)}`; };
  const detail = (s: api.Subscription) => [
    s.mine ? s.account ?? "Sin cuenta" : s.member ?? "Un familiar",
    s.mine && s.member && `para ${s.member}`,
    s.covered && `tu parte ${money(s.covered)}`,
  ].filter(Boolean).join(" · ");

  async function run(work: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    try { await work(); } catch (e) { toast(String(e)); } finally { busy = false; }
  }
  const editSchedule = (s: api.Subscription) => { const view = views.find(v => v.schedule.id === s.scheduleId); if (view) openSchedule(view, true); };
  const familyOf = async (s: api.Subscription, memberId: number) => {
    const details = await api.familyDetails(memberId), subscription = details.subscriptions.find(f => f.id === s.scheduleId);
    return subscription ? { memberId, subscription, cards: details.cards } : null;
  };
  const edit = (s: api.Subscription) => run(async () => {
    if (s.memberId === null) editSchedule(s); else family = await familyOf(s, s.memberId);
  });

  // Yours can be undone; a family one asks first, in its form.
  const remove = (s: api.Subscription) => run(async () => {
    if (s.memberId === null) return removeSchedule(s.scheduleId);
    const found = await familyOf(s, s.memberId);
    if (found) family = { ...found, removing: true };
  });

  // Clicking a row only shows the subscription; editing it is its own button.
  const open = (s: api.Subscription) => run(async () => {
    const own = views.find(v => v.schedule.id === s.scheduleId)?.schedule;
    const shared = s.memberId === null ? null : (await familyOf(s, s.memberId))?.subscription;
    openDetail({
      name: s.name, mark: markOf({ name: s.name, fallback: "repeat" }), cents: s.amount, chip: dueChip(s.nextDate, app.today, "Se cobra"),
      facts: [
        [left(s) < 0 ? "Se debía pagar" : "Próximo cobro", s.nextDate && longDate(s.nextDate, app.today)],
        ["Se cobra", shared?.frequency ? every(shared.frequency) : repeats(own?.recurrence)],
        ["Lo paga", s.mine ? "Tú" : s.member],
        ["Para", s.mine && s.member],
        ["Sale de", shared?.paymentLabel ?? s.account ?? "Sin cuenta"],
        ["Tu parte", s.covered > 0 && money(s.covered)],
        ["Al año", money(s.yearly)],
        ["Antes costaba", s.previous !== null && s.amount > s.previous && money(s.previous)],
        ["Registro", recording(own?.autoPost ?? shared?.autoPost)],
      ],
      actions: [
        { label: "Editar", icon: "edit", run: () => edit(s) },
        ...(s.nextDate && left(s) <= 0 ? [{ label: "Ya se pagó", icon: "check", primary: true, run: () => paid(s) }] : []),
      ],
    });
  });
  const paid = (s: api.Subscription) => run(async () => {
    if (s.memberId !== null) { rememberPosted(await api.postFamilySubscription(s.memberId, s.scheduleId)); return refresh(); }
    const item = upcoming.find(u => u.scheduleId === s.scheduleId && u.date === s.nextDate);
    if (!item) throw new Error("Ese pago ya cambió. Inténtalo de nuevo.");
    if (asksSource(item)) openPayment(item); else await pay(item, { occurrence: item.date });
  });
</script>

{#snippet group(title: string, subs: api.Subscription[])}
  <section class="card">
    <div class="card-h"><h2>{title}</h2><span class="total"><b class="num">{money(sum(subs, s => s.monthly))}</b> al mes</span></div>
    <ul class="list">
      {#each subs as s (s.scheduleId)}
        {@const n = left(s)}
        <li class="row" use:opens={() => open(s)} oncontextmenu={e => showMenu(e, [["Editar…", () => edit(s)], n <= 0 && ["Ya se pagó", () => paid(s)], null, [s.memberId === null ? "Eliminar" : "Eliminar…", () => remove(s)]])}>
          <Merchant mark={markOf({ name: s.name, fallback: "repeat" })} />
          <div class="grow">
            <p class="title"><button type="button" class="edit-name" title="Ver la suscripción" aria-haspopup="dialog">{s.name}</button>
              {#if s.previous !== null && s.amount > s.previous}<span class="chip warn">Subió de {money(s.previous)}</span>{/if}</p>
            <p class="meta">{detail(s)}{#if byCost}{" · "}{Math.round(s.monthly / Math.max(1, sum(subs, x => x.monthly)) * 100)}% del total{/if}</p>
          </div>
          {#if s.nextDate}
            <div class="when">
              {#if n < 0}<span class="chip warn">{late(-n)}</span>{:else}<span class:soon={n <= 7}>{inDays(n)}</span>{/if}
              <p class="meta">{day(s.nextDate)}</p>
            </div>
            {#if n <= 0}<button type="button" class="btn sm" disabled={busy} aria-label="Ya se pagó {s.name}" onclick={() => paid(s)}><Icon name="check" />Ya se pagó</button>{/if}
          {/if}
          <div class="price"><b class="num">{money(s.amount)}</b><p class="meta"><span class="num">{money(s.yearly)}</span> al año</p></div>
          <button type="button" class="btn icon sm ghost" title="Editar" aria-label="Editar {s.name}" onclick={() => edit(s)}><Icon name="edit" /></button>
          <button type="button" class="btn icon sm ghost" title="Eliminar" aria-label="Eliminar {s.name}" disabled={busy} onclick={() => remove(s)}><Icon name="trash" /></button>
          {#if byCost}<div class="bar cost" aria-hidden="true"><span style="width:{s.monthly / Math.max(1, subs[0].monthly) * 100}%"></span></div>{/if}
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

<Topbar title="Suscripciones" sub="Lo que se cobra una y otra vez">
  {#snippet actions()}<button class="btn primary" onclick={() => openSchedule(null, true)}><Icon name="plus" />Suscripción</button>{/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if list}
  <section class="kpis" hidden={off("totales")}>
    <Kpi label="Al mes" cents={sum(mine, s => s.monthly)} note="Lo que pagas tú" />
    <Kpi label="Al año" cents={sum(mine, s => s.yearly)} note="Lo que pagas tú" />
    {#if covered}<Kpi label="Te cubren al mes" cents={covered} note="Tu parte, pagada por tu familia" />{/if}
    {#if next}<Kpi label="Tu próximo cobro" cents={next.amount} note={`${next.name} · ${inDays(left(next))}`} onclick={() => open(next)} hint="Ver la suscripción" />{/if}
    {#if raised}<Kpi tone="warn" label="Subieron de precio" value={String(raised)} />{/if}
  </section>
  {#if mine.length}{@render group("Las pagas tú", mine)}{/if}
  {#if theirs.length && !off("familia")}{@render group("Las paga tu familia", theirs)}{/if}
  {#if !list.length}<section class="card"><p class="muted">Aún no hay suscripciones. Agrega Netflix, el gimnasio o la renta.</p></section>{/if}
{/if}

{#if family}
  <FamilySubscriptionDialog removing={family.removing} subscription={family.subscription} memberId={family.memberId} cards={family.cards} oncard={() => void refresh()} accounts={app.accounts.filter(a => !a.closed)}
    onClose={() => family = null} onSaved={deleted => { toast(deleted ? "Suscripción eliminada" : "Suscripción actualizada"); void refresh(); }} />
{/if}

<style>
  .list { padding: 0; margin: 0; }
  .row { padding-inline: var(--space-2); }
  .total { margin-left: auto; color: var(--muted); }
  .total b { color: var(--ink); }
  .when, .price { text-align: right; white-space: nowrap; }
  .when { color: var(--muted); }
  .when .soon { color: var(--ink); font-weight: 600; }
  .price { min-width: 9rem; }
  /* On its own line, so every bar has the same length to compare against. */
  .row:has(> .cost) { flex-wrap: wrap; }
  .cost { flex: 1 0 100%; }
</style>
