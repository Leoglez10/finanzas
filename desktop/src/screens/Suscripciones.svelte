<script lang="ts">
  import * as api from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { openSchedule } from "../lib/dialogs.svelte";
  import { money, parseDay } from "../lib/format";
  import Icon from "../components/Icon.svelte";
  import Kpi from "../components/Kpi.svelte";
  import Topbar from "../components/Topbar.svelte";

  let list = $state<api.Subscription[] | null>(null);
  let views = $state<api.ScheduleView[]>([]);
  let error = $state("");
  $effect(() => {
    void app.version;
    Promise.all([api.subscriptions(), api.schedules()]).then(([s, v]) => { list = s; views = v; error = ""; }).catch(e => error = String(e));
  });
  // Family cards pay their own charges: they are listed, not added to your totals.
  let monthly = $derived((list ?? []).filter(s => s.mine).reduce((t, s) => t + s.monthly, 0));
  let yearly = $derived((list ?? []).filter(s => s.mine).reduce((t, s) => t + s.yearly, 0));
  let covered = $derived((list ?? []).reduce((t, s) => t + s.coveredMonthly, 0));
  let raised = $derived((list ?? []).filter(s => s.previous !== null && s.amount > s.previous).length);
  const day = (iso: string) => parseDay(iso).toLocaleDateString("es-MX", { day: "numeric", month: "short" });
</script>

<Topbar title="Suscripciones" sub="Lo que se cobra una y otra vez">
  {#snippet actions()}<button class="btn primary" onclick={() => openSchedule()}><Icon name="plus" />Suscripción</button>{/snippet}
</Topbar>

{#if error}<p class="err" role="alert">{error}</p>{/if}
{#if list}
  <section class="kpis">
    <Kpi label="Al mes" cents={monthly} note="Lo que pagas tú" />
    <Kpi label="Al año" cents={yearly} />
    {#if covered}<Kpi label="Te cubren al mes" cents={covered} note="Tu parte, pagada por tu familia" />{/if}
    <Kpi tone={raised ? "warn" : undefined} label="Subieron de precio" value={String(raised)} />
  </section>
  <section class="card">
    {#if list.length}
      <ul class="list">
        {#each list as s (s.scheduleId)}
          {@const view = views.find(v => v.schedule.id === s.scheduleId)}
          <li class="row">
            <Icon name="repeat" />
            <div class="grow">
              <p class="title">{#if view && !s.member}<button class="text-link" onclick={() => openSchedule(view)}>{s.name}</button>{:else}{s.name}{/if}
                {#if s.previous !== null && s.amount > s.previous}<span class="chip">Subió de {money(s.previous)}</span>{/if}
                {#if s.covered}<span class="chip">Cubierto por {s.member}</span>{/if}</p>
              <p class="meta">{s.account ?? "Lo paga un familiar"}{s.member ? ` · ${s.member}` : ""}{s.nextDate ? ` · Próximo: ${day(s.nextDate)}` : ""}{s.covered ? ` · Tu parte: ${money(s.covered)}` : ""}</p>
            </div>
            <div class="price"><b class="num">{money(s.amount)}</b><p class="meta num">{money(s.yearly)} al año</p></div>
          </li>
        {/each}
      </ul>
    {:else}<p class="muted">Aún no hay suscripciones. Agrega Netflix, el gimnasio o la renta.</p>{/if}
  </section>
{/if}

<style>
  .price { text-align: right; }
  .list { padding: 0; margin: 0; }
</style>
