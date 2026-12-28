// How each tab can be laid out. The first view of a tab is the original one, so nothing changes until the user picks another.
// Resumen is not here: it has its own widget editor (lib/dashboard.ts).

export interface ViewDef { id: string; label: string; icon: string; tiles?: boolean }
export interface TabDef { views: ViewDef[]; sections: [id: string, label: string][] }
export type Size = "s" | "m" | "l";
export interface Pref { view: string; size: Size; compact: boolean; hidden: string[] }
export type Prefs = Record<string, Pref>;

const LIST: ViewDef = { id: "lista", label: "Lista", icon: "v-rows" };
const TILES: ViewDef = { id: "cuadros", label: "Cuadros", icon: "v-tiles", tiles: true };
const BOARD: ViewDef = { id: "tablero", label: "Columnas", icon: "v-columns" };
const SIDE: ViewDef = { id: "lado", label: "Lado a lado", icon: "v-split" };
const TOTALS: [string, string] = ["totales", "Totales"];

export const TABS: Record<string, TabDef> = {
  movimientos: { views: [LIST, TILES, { id: "categorias", label: "Por categoría", icon: "v-groups" }], sections: [TOTALS, ["cajitas", "Cajitas de la cuenta"]] },
  presupuesto: { views: [{ ...LIST, label: "Tabla" }, TILES, { id: "gasto", label: "Por gasto", icon: "v-bars" }], sections: [["totales", "Resumen del mes"], ["sugerencias", "Sugerencias"], ["ingresos", "Ingresos"]] },
  proximos: { views: [LIST, TILES, BOARD], sections: [TOTALS, ["programados", "Pagos programados"]] },
  suscripciones: { views: [LIST, TILES, { id: "costo", label: "Por costo", icon: "v-bars" }], sections: [TOTALS, ["familia", "Las paga tu familia"]] },
  calendario: { views: [{ id: "mes", label: "Mes", icon: "cal" }, { id: "agenda", label: "Agenda", icon: "v-rows" }, SIDE], sections: [["registrados", "Ya registrados"], ["familia", "Lo que paga tu familia"]] },
  deseos: { views: [TILES, LIST, { id: "fecha", label: "Por fecha", icon: "v-groups", tiles: true }], sections: [TOTALS] },
  deudas: { views: [{ ...LIST, label: "Detalle" }, TILES, { id: "tabla", label: "Comparar", icon: "v-table" }], sections: [TOTALS, ["consejos", "Qué te recomiendo"], ["otras", "Otras deudas"]] },
  reportes: { views: [{ ...LIST, label: "Completo" }, { ...BOARD }, { id: "comparar", label: "Comparar", icon: "v-table" }], sections: [TOTALS, ["patrimonio", "Patrimonio"], ["meses", "Mes contra mes"], ["categorias", "Por categoría"], ["comercios", "Por comercio"]] },
  tarjetas: { views: [{ id: "mazo", label: "Tarjetas", icon: "card" }, LIST, SIDE], sections: [["suscripciones", "Suscripciones"], ["meses", "Compras a meses"], ["cargos", "Cargos"]] },
  apartados: { views: [TILES, LIST, { id: "saldo", label: "Por saldo", icon: "v-bars" }], sections: [["totales", "Total guardado"], ["historial", "Historial"]] },
  familia: { views: [LIST, TILES, BOARD], sections: [TOTALS, ["suscripciones", "Suscripciones"], ["gastos", "Gastos"], ["cubierto", "Lo que le cubren"]] },
};

/** The tab a route belongs to; accounts share the Movimientos layout. "" when the screen has no views. */
export function tabOf(route: string): string {
  const screen = route.split(/[/?]/)[0], tab = screen.startsWith("cuenta-") ? "movimientos" : screen;
  return Object.hasOwn(TABS, tab) ? tab : "";
}

export const defaultPref = (tab: string): Pref => ({ view: TABS[tab].views[0].id, size: "m", compact: false, hidden: [] });

/** Saved preferences, cleaned up: anything unknown or damaged falls back to the original layout. */
export function readPrefs(saved: string | null): Prefs {
  let raw: Record<string, Partial<Pref> | null> = {};
  try { const v = JSON.parse(saved ?? "{}"); if (v && typeof v === "object") raw = v; } catch { /* defaults */ }
  return Object.fromEntries(Object.entries(TABS).map(([tab, def]) => {
    const p = raw[tab] ?? {}, base = defaultPref(tab);
    return [tab, {
      view: def.views.some(v => v.id === p.view) ? p.view! : base.view,
      size: p.size === "s" || p.size === "l" ? p.size : "m",
      compact: p.compact === true,
      hidden: Array.isArray(p.hidden) ? def.sections.map(([id]) => id).filter(id => p.hidden!.includes(id)) : [],
    }];
  }));
}
