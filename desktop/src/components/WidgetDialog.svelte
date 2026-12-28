<script lang="ts">
  // Makes or changes a widget of Resumen, drawing it as it is while the choices change.
  import { untrack } from "svelte";
  import * as api from "../lib/api";
  import { app, go, refresh } from "../lib/app.svelte";
  import { widgetDialog } from "../lib/dialogs.svelte";
  import { categoryColor } from "../lib/format";
  import { SHOPS, type Shop } from "../lib/marks";
  import { parseCents } from "../lib/quick-parse";
  import { remember } from "../lib/undo.svelte";
  import * as w from "../lib/widgets";
  import DatePicker from "./DatePicker.svelte";
  import Icon from "./Icon.svelte";
  import WidgetView from "./WidgetView.svelte";

  let dialog: HTMLDialogElement;
  let draft = $state<api.WidgetSpec>({ ...w.DEFAULTS });
  let data = $state.raw<api.WidgetData | null>(null);
  let problem = $state(""), error = $state(""), titleError = $state(""), busy = $state(false);
  let groups = $state.raw<api.CategoryGroup[]>([]);

  $effect(() => { if (widgetDialog.open) untrack(fill); });
  function fill() {
    draft = w.fit({ ...w.DEFAULTS, ...widgetDialog.spec });
    error = titleError = ""; busy = false;
    api.categoriesGrouped().then(g => groups = g).catch(() => {});
    if (!dialog.open) dialog.showModal();
  }
  const set = (patch: Partial<api.WidgetSpec>) => { const before = $state.snapshot(draft); draft = w.regoal(before, w.fit({ ...before, ...patch })); };
  const flip = (list: number[], id: number) => list.includes(id) ? list.filter(x => x !== id) : [...list, id];

  // The preview asks for the numbers once the choices stop changing for a moment; a late answer is dropped.
  $effect(() => {
    if (!widgetDialog.open) return;
    void app.version;
    const spec = $state.snapshot(draft), { start, end } = widgetDialog;
    let live = true;
    const timer = setTimeout(() => api.previewWidget({ ...spec, title: spec.title.trim() || "Sin título" }, start, end)
      .then(d => { if (live) { data = d; problem = ""; } }).catch(e => { if (live) problem = String(e); }), 120);
    return () => { live = false; clearTimeout(timer); };
  });
  let size = $derived(w.ownDef(0, draft).size);

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (!draft.title.trim()) { titleError = "Ponle un título"; dialog.querySelector<HTMLInputElement>("#widget-name")?.focus(); return; }
    const id = widgetDialog.id, before = $state.snapshot(widgetDialog.spec);
    busy = true; error = "";
    try {
      const saved = await api.saveWidget(id, $state.snapshot(draft));
      if (id !== null && before) remember("Widget guardado", () => api.saveWidget(id, before).then(refresh));
      else remember("Widget creado", () => api.deleteWidget(saved).then(refresh));
      await refresh();
      dialog.close();
      if (id === null) go(`resumen?widget=${saved}`);
    } catch (e) { error = String(e); } finally { busy = false; }
  }
  async function remove() {
    const id = widgetDialog.id!, before = $state.snapshot(widgetDialog.spec)!;
    busy = true; error = "";
    try {
      await api.deleteWidget(id);
      remember(`${before.title} eliminado`, () => api.saveWidget(id, before, true).then(refresh));
      await refresh();
      dialog.close();
    } catch (e) { error = String(e); } finally { busy = false; }
  }
  function duplicate() { widgetDialog.id = null; draft.title = `${draft.title.slice(0, 52)} (copia)`; }

  let movements = $derived(draft.source === "movements");
  let note = $derived(draft.source === "note");
  let filtered = $derived([draft.categories.length, draft.accounts.length, draft.text, draft.shop, draft.min !== null, draft.max !== null, draft.includeOffBudget, draft.exceptCategories.length, draft.exceptAccounts.length, draft.exceptText, draft.weekdays.length].filter(Boolean).length);
  type Key = keyof api.WidgetSpec;
  type Toggle = { [K in Key]: api.WidgetSpec[K] extends boolean ? K : never }[Key];
  let toggles = $derived(([
    ["showTitle", "Título", true], ["showTotal", draft.component === "figure" ? "Periodo y cambio" : "Total", !note], ["showIcons", "Iconos", draft.component === "list"], ["center", "Centrado", true], ["showLogo", "Logo de la cuenta", draft.accounts.length === 1],
    ["showShare", "Porcentajes", ["list", "table", "bars", "donut", "stack", "ring", "gauge", "progress"].includes(draft.component)], ["decimals", "Centavos", !note && draft.measure !== "count"], ["dense", "Más compacto", ["list", "table", "bars", "progress"].includes(draft.component)],
  ] as [Toggle, string, boolean][]).filter(([, , shown]) => shown));
</script>

{#snippet choose(key: "source" | "period" | "kind" | "group" | "measure" | "sort" | "goalKind" | "link" | "show", label: string, options: Record<string, string>, only?: string[])}
  <label class="field">{label}<select class="input" value={draft[key]} onchange={e => set({ [key]: e.currentTarget.value })}>
    {#each Object.entries(options).filter(([v]) => !only || only.includes(v)) as [value, text] (value)}<option {value}>{text}</option>{/each}
  </select></label>
{/snippet}
{#snippet amount(key: "goal" | "min" | "max", label: string, placeholder: string)}
  <label class="field">{label}<input class="input num" inputmode="decimal" autocomplete="off" {placeholder} value={draft[key] === null ? "" : (draft[key]! / 100).toFixed(2)}
    onchange={e => { const cents = parseCents(e.currentTarget.value); set({ [key]: cents && cents > 0 ? cents : null }); }} /></label>
{/snippet}
{#snippet whole(key: "goal" | "limit" | "width" | "height", label: string, max: number)}
  <label class="field">{label}<input class="input num" type="number" min="1" {max} placeholder="Auto" value={draft[key]}
    onchange={e => { const n = Math.round(e.currentTarget.valueAsNumber); set({ [key]: n >= 1 ? Math.min(max, n) : null }); e.currentTarget.value = String(draft[key] ?? ""); }} /></label>
{/snippet}
{#snippet pickMany(key: "categories" | "accounts" | "exceptCategories" | "exceptAccounts" | "weekdays", label: string, options: { id: number; name: string; color?: string }[], none = "todas")}
  <fieldset class="field"><legend>{label} <span class="opt">· {draft[key].length ? `${draft[key].length} elegida${draft[key].length === 1 ? "" : "s"}` : none}</span></legend>
    <div class="many">
      {#each options as o (o.id)}<label class="pick"><input type="checkbox" checked={draft[key].includes(o.id)} onchange={() => set({ [key]: flip($state.snapshot(draft[key]), o.id) })} />{#if o.color}<i style="background:{o.color}"></i>{/if}<span>{o.name}</span></label>{/each}
    </div></fieldset>
{/snippet}

<dialog bind:this={dialog} class="widget" aria-labelledby="widget-title" onclose={() => widgetDialog.open = false}>
  {#if widgetDialog.open}
    <form novalidate onsubmit={save}>
      <div class="dlg-h"><div><h2 id="widget-title">{widgetDialog.id === null ? "Nuevo widget" : "Editar widget"}</h2><p>También puedes pedírselo a tu agente de IA con tus palabras.</p></div>
        <button class="btn icon ghost" type="button" onclick={() => dialog.close()} aria-label="Cerrar"><Icon name="x" /></button></div>
      <div class="split">
        <div class="form">
          {#if widgetDialog.id === null}
            <div class="starts" role="group" aria-label="Empezar con">
              {#each w.TEMPLATES as t (t.name)}<button class="btn sm" type="button" onclick={() => { draft = { ...w.DEFAULTS, ...t.spec }; titleError = ""; }}><Icon name={t.icon} />{t.name}</button>{/each}
            </div>
          {/if}
          <label class="field">Título<!-- svelte-ignore a11y_autofocus (inside a modal <dialog> autofocus picks the first field, as intended) -->
            <input class="input" id="widget-name" maxlength="60" autocomplete="off" autofocus bind:value={draft.title} oninput={() => titleError = ""} placeholder="Comidas fuera" aria-invalid={!!titleError || undefined} aria-describedby={titleError ? "widget-name-error" : undefined} />
            {#if titleError}<p class="err" id="widget-name-error" role="alert">{titleError}</p>{/if}</label>
          <div class="two">
            {@render choose("source", "Datos", w.SOURCES)}
            {#if movements || draft.source === "netWorth" || draft.source === "budget"}{@render choose("period", "Periodo", w.PERIODS)}
            {:else if draft.source === "upcoming"}<label class="field">Días hacia adelante<input class="input num" type="number" min="1" max="365" value={draft.days} onchange={e => { const n = Math.round(e.currentTarget.valueAsNumber); set({ days: n >= 1 ? Math.min(365, n) : 30 }); e.currentTarget.value = String(draft.days); }} /></label>{/if}
          </div>
          {#if draft.period === "custom" && (movements || draft.source === "netWorth" || draft.source === "budget")}
            <div class="two"><div class="field"><span>Desde</span><DatePicker label="Desde" bind:value={() => draft.start ?? "", start => set({ start })} /></div><div class="field"><span>Hasta</span><DatePicker label="Hasta" bind:value={() => draft.end ?? "", end => set({ end })} /></div></div>
          {/if}
          {#if !note}
            <div class="field"><span id="widget-as">Se ve como</span>
              <div class="seg wrap" role="group" aria-labelledby="widget-as">{#each w.componentsOf(draft.source) as c (c)}<button type="button" aria-pressed={draft.component === c} onclick={() => set({ component: c })}>{w.COMPONENTS[c]}</button>{/each}</div></div>
          {/if}
          <label class="field">{note ? "Texto" : "Nota al pie"}<textarea class="input" rows={note ? 5 : 1} maxlength="1000" bind:value={draft.note} placeholder={note ? "Lo que quieras tener a la vista" : "Opcional"}></textarea></label>

          {#if !note}
            {#if w.showsOf(draft.source).length > 1}{@render choose("show", "Qué cifra", w.SHOWS, w.showsOf(draft.source))}{/if}
            {#if movements || draft.source === "upcoming" || draft.source === "netWorth"}
              <details open><summary>Cálculo</summary><div class="part">
                <div class="two">
                  {#if draft.source !== "netWorth"}{@render choose("kind", "Contar", w.KINDS)}{/if}
                  {#if draft.source !== "upcoming"}{@render choose("group", draft.source === "netWorth" ? "Un punto por" : "Agrupar por", w.GROUPS, w.groupsOf(draft.source))}{/if}
                  {#if movements}{@render choose("measure", "Medida", w.MEASURES)}{/if}
                </div>
                {#if movements || draft.source === "netWorth"}<label class="check"><input type="checkbox" class="switch" role="switch" bind:checked={draft.compare} />Comparar con el periodo anterior</label>{/if}
                {#if movements && ["day", "week", "month", "year"].includes(draft.group) && ["sum", "count"].includes(draft.measure)}<label class="check"><input type="checkbox" class="switch" role="switch" bind:checked={draft.running} />Ir acumulando</label>{/if}
              </div></details>
            {/if}
            <details open={draft.goal !== null || w.METERS.includes(draft.component)}><summary>Meta y orden</summary><div class="part">
              <div class="two">{#if draft.measure === "count"}{@render whole("goal", "Meta (movimientos)", 1000000)}{:else}{@render amount("goal", "Meta", "Sin meta")}{/if}{#if draft.goal !== null}{@render choose("goalKind", "La meta es", w.GOAL_KINDS)}{/if}</div>
              {#if draft.component !== "figure"}<div class="two">{@render choose("sort", "Orden", w.SORTS)}{@render whole("limit", "Cuántos mostrar", 50)}</div>{/if}
            </div></details>
            <details><summary>Filtros{#if filtered}<span class="chip brand">{filtered}</span>{/if}</summary><div class="part">
              <label class="field">Que contenga<input class="input" maxlength="200" autocomplete="off" bind:value={draft.text} placeholder="Uber, renta, regalo…" /></label>
              <label class="field">Que no contenga<input class="input" maxlength="200" autocomplete="off" bind:value={draft.exceptText} placeholder="Varios, separados por comas" /></label>
              {#if movements || draft.source === "budget"}{@render pickMany("categories", "Categorías", groups.flatMap(g => g.categories.filter(c => !c.hidden || draft.categories.includes(c.id)).map(c => ({ id: c.id, name: c.name, color: categoryColor(c.id) }))))}{/if}
              {#if movements || ["accounts", "upcoming", "debts", "installments"].includes(draft.source)}{@render pickMany("accounts", "Cuentas", [...draft.accounts.includes(0) ? [{ id: 0, name: "Cuenta eliminada" }] : [], ...app.accounts.filter(a => !a.closed || draft.accounts.includes(a.id)).map(a => ({ id: a.id, name: a.name }))])}{/if}
              {#if movements || draft.source === "budget"}{@render pickMany("exceptCategories", "Sin contar estas categorías", groups.flatMap(g => g.categories.filter(c => !c.hidden || draft.exceptCategories.includes(c.id)).map(c => ({ id: c.id, name: c.name, color: categoryColor(c.id) }))), "ninguna")}{/if}
              {#if movements || ["accounts", "upcoming", "debts", "installments"].includes(draft.source)}{@render pickMany("exceptAccounts", "Sin contar estas cuentas", app.accounts.filter(a => !a.closed || draft.exceptAccounts.includes(a.id)).map(a => ({ id: a.id, name: a.name })), "ninguna")}{/if}
              {#if movements}
                {@render pickMany("weekdays", "Días de la semana", ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"].map((name, i) => ({ id: i + 1, name })), "todos")}
                <div class="two">{@render amount("min", "Desde este monto", "Cualquiera")}{@render amount("max", "Hasta este monto", "Cualquiera")}</div>
                <label class="field">Tienda<select class="input" value={draft.shop ?? ""} onchange={e => set({ shop: (e.currentTarget.value || null) as Shop | null })}><option value="">Cualquiera</option>{#each Object.entries(SHOPS) as [value, shop] (value)}<option {value}>{shop.label}</option>{/each}</select></label>
              {/if}
              {#if movements || draft.source === "accounts"}<label class="check"><input type="checkbox" class="switch" role="switch" bind:checked={draft.includeOffBudget} />{movements ? "Incluir cuentas fuera del presupuesto" : "Incluir tarjetas, cajitas y deudas"}</label>{/if}
            </div></details>
          {/if}
          <details open><summary>Aspecto</summary><div class="part">
            <fieldset class="field"><legend>Color</legend><div class="swatches">
              {#each Object.entries(w.COLORS) as [value, name] (value)}<label title={name} class:auto={value === "auto"} style="--c:{w.tokenOf(value)}"><input type="radio" name="widget-color" {value} bind:group={draft.color} aria-label={name} />{#if value === "auto"}A{/if}</label>{/each}
            </div></fieldset>
            <div class="exact"><label class="check"><input type="checkbox" class="switch" role="switch" checked={draft.tint !== null} onchange={e => draft.tint = e.currentTarget.checked ? "#820AD1" : null} />Color exacto</label>{#if draft.tint !== null}<input type="color" aria-label="Color exacto" bind:value={draft.tint} />{/if}</div>
            {#if !note}<label class="field">Texto bajo el número<input class="input" maxlength="80" autocomplete="off" bind:value={draft.caption} placeholder="El periodo" /></label>{/if}
            <div class="field"><span id="widget-bg">Fondo</span><div class="seg" role="group" aria-labelledby="widget-bg">{#each Object.entries(w.BACKGROUNDS) as [value, name] (value)}<button type="button" aria-pressed={draft.background === value} onclick={() => draft.background = value}>{name}</button>{/each}</div></div>
            <div class="field"><span id="widget-icon">Icono</span><div class="icons" role="group" aria-labelledby="widget-icon">
              <button type="button" class="btn sm" aria-pressed={draft.icon === null} onclick={() => draft.icon = null}>Ninguno</button>
              {#each w.ICONS as icon (icon)}<button type="button" class="btn icon sm" aria-label="Icono {icon}" aria-pressed={draft.icon === icon} onclick={() => draft.icon = icon}><Icon name={icon} /></button>{/each}
            </div></div>
            <div class="checks">{#each toggles as [key, label] (key)}<label class="check"><input type="checkbox" class="switch" role="switch" bind:checked={draft[key]} />{label}</label>{/each}</div>
            {@render choose("link", "Al hacer clic abre", app.settings?.debts_page ? w.LINKS : Object.fromEntries(Object.entries(w.LINKS).filter(([k]) => k !== "deudas" || draft.link === k)))}
            {#if widgetDialog.id === null}<div class="two">{@render whole("width", "Columnas (de 6)", 6)}{@render whole("height", "Filas", 6)}</div>{/if}
          </div></details>
        </div>
        <aside class="preview" aria-label="Vista previa">
          <div class="body" style="height:{size[1] * 100 + (size[1] - 1) * 16}px"><WidgetView spec={draft} {data} error={problem || null} /></div>
          {#if data?.leftOut && !draft.includeOffBudget}<p class="hint">{data.leftOut} movimiento{data.leftOut === 1 ? "" : "s"} de cuentas fuera del presupuesto no se cuenta{data.leftOut === 1 ? "" : "n"}.</p>{/if}
        </aside>
      </div>
      <div class="dlg-f">
        {#if widgetDialog.id !== null}<div class="left"><button class="btn sm ghost" type="button" disabled={busy} onclick={remove}><Icon name="trash" />Eliminar</button><button class="btn sm ghost" type="button" disabled={busy} onclick={duplicate}><Icon name="plus" />Duplicar</button></div>{/if}
        {#if error}<p class="err" role="alert">{error}</p>{/if}
        <button class="btn" type="button" onclick={() => dialog.close()}>Cancelar</button><button class="btn primary" disabled={busy || !!problem}>{widgetDialog.id === null ? "Crear widget" : "Guardar"}</button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  dialog.widget { width: min(980px, calc(100vw - 32px)); height: min(760px, calc(100vh - 48px)); }
  .split { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr); border-top: 1px solid var(--border); margin-top: var(--space-3); }
  .form { overflow-y: auto; padding: var(--space-4); display: grid; gap: var(--space-4); align-content: start; }
  .preview { overflow-y: auto; padding: var(--space-4); background: var(--canvas); border-left: 1px solid var(--border); display: grid; gap: var(--space-2); align-content: center; }
  .preview .body { container: widget / size; max-width: 100%; }
  .starts { display: flex; flex-wrap: wrap; gap: 6px; }
  .seg.wrap { flex-wrap: wrap; justify-self: start; }
  details { border-top: 1px solid var(--border); padding-top: var(--space-3); }
  summary { cursor: pointer; font-weight: 650; }
  summary .chip { margin-left: var(--space-2); }
  .part { display: grid; gap: var(--space-4); padding-top: var(--space-3); }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { padding: 0; margin-bottom: 6px; }
  .many { display: flex; flex-wrap: wrap; gap: 6px; max-height: 148px; overflow-y: auto; }
  .pick { display: inline-flex; align-items: center; gap: 6px; max-width: 100%; padding: 4px 9px; border: 1px solid var(--border); border-radius: var(--r-control); font-weight: 500; cursor: pointer; }
  .pick span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pick i { width: 8px; height: 8px; border-radius: 50%; flex: none; }
  .pick input { margin: 0; }
  .pick:has(:checked) { border-color: var(--ink); background: var(--surface-2); }
  .checks { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: var(--space-2) var(--space-3); }
  .check { display: flex; align-items: center; gap: var(--space-2); font-weight: 500; cursor: pointer; }
  .swatches { flex-wrap: wrap; }
  .swatches label.auto { background: var(--surface-2); border: 1px solid var(--border); }
  .exact { display: flex; align-items: center; gap: var(--space-3); min-height: 32px; }
  .exact input[type="color"] { width: 44px; height: 32px; padding: 2px; border: 1px solid var(--border); border-radius: var(--r-control); background: none; cursor: pointer; }
  .icons { display: flex; flex-wrap: wrap; gap: 4px; }
  .icons [aria-pressed="true"] { border-color: var(--ink); background: var(--surface-2); }
  @media (width < 760px) { .split { grid-template-columns: 1fr; overflow-y: auto; } .form { overflow: visible; } .preview { border-left: 0; border-top: 1px solid var(--border); order: -1; } }
</style>
