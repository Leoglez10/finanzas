<script lang="ts">
  import * as api from "../lib/api";
  import { nothing, step } from "../lib/agent-notice";
  import { app, go } from "../lib/app.svelte";
  import { money } from "../lib/format";
  import Icon from "./Icon.svelte";

  const SHOWN = 3;
  let notice = $state.raw(nothing);
  // Derived: every data change reloads the profiles, and only another profile must reset the notice.
  let profile = $derived(app.profiles.active);
  $effect(() => {
    void profile; // another profile starts over: its past is not news
    notice = nothing;
    let live = true;
    const look = () => api.agentActivity().then(list => { if (live) notice = step(notice, list); }).catch(() => {});
    void look();
    const timer = setInterval(look, 1000);
    return () => { live = false; clearInterval(timer); };
  });
  const close = () => notice = { ...notice, done: [] };
  function see(change: api.AgentChange) { notice = { ...notice, done: notice.done.filter(c => c !== change) }; go(change.route); }
</script>

<div class="agent" role="status" aria-live="polite">
  {#if notice.working}
    <p class="box working"><span class="pulse" aria-hidden="true"></span>{notice.working} está usando Finanzas…</p>
  {:else if notice.done.length}
    <div class="box">
      <div class="head"><b>{notice.who} terminó</b><button class="btn icon sm ghost" type="button" aria-label="Cerrar aviso" onclick={close}><Icon name="x" /></button></div>
      <ul>
        {#each notice.done.slice(0, SHOWN) as c (c.at)}
          <li><span class="what">{c.text}</span>{#if c.amount !== null}<b class="num">{money(Math.round(c.amount * 100), true)}</b>{/if}<button class="link" type="button" aria-label="Ver {c.text}" onclick={() => see(c)}>Ver</button></li>
        {/each}
      </ul>
      {#if notice.done.length > SHOWN}<p class="muted">y {notice.done.length - SHOWN} más</p>{/if}
    </div>
  {/if}
</div>

<style>
  .agent { position: fixed; right: 24px; bottom: 24px; z-index: 55; width: min(340px, calc(100vw - 48px)); display: grid; justify-items: end; pointer-events: none; }
  .box { margin: 0; padding: 12px 14px; border: 1px solid var(--border); border-radius: var(--r-panel); background: var(--surface); box-shadow: var(--shadow-float); pointer-events: auto; }
  div.box { width: 100%; }
  .working { display: flex; align-items: center; gap: 10px; font-weight: 550; }
  .pulse { width: 8px; height: 8px; border-radius: 50%; background: var(--income); animation: pulse 1.2s ease-in-out infinite alternate; }
  @keyframes pulse { to { opacity: .3; } }
  @media (prefers-reduced-motion: reduce) { .pulse { animation: none; } }
  .head { display: flex; align-items: center; justify-content: space-between; }
  ul { list-style: none; margin: 4px 0 0; padding: 0; }
  li { display: flex; align-items: center; gap: 10px; padding: 6px 0; }
  .what { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
