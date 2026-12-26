// Resumen widgets on a grid: each one keeps its own cell (x, y) and size (w, h), in columns and rows.
// Widgets fall up until they touch another, so there are never empty rows. Saved in the profile's database, where agents can change it too.

export type Size = [w: number, h: number];
export interface WidgetDef { id: string; title: string; size: Size; /** The S, M, L and XL buttons. */ sizes: Size[]; min: Size; hidden?: boolean }
export interface Slot { id: string; hidden: boolean; x: number; y: number; w: number; h: number }
/** `narrow` is null until the user arranges the narrow window; meanwhile it is worked out from `wide`. */
export interface Layout { wide: Slot[]; narrow: Slot[] | null }

export const WIDE = 6, NARROW = 4, MAX_ROWS = 6;
export const SIZE_NAMES = ["S", "M", "L", "XL"];

const list = (id: string, title: string, size: Size = [3, 3]): WidgetDef => ({ id, title, size, sizes: [[2, 2], [3, 3], [4, 4], [6, 4]], min: [2, 2] });
const figure = (id: string, title: string): WidgetDef => ({ id, title, size: [2, 1], sizes: [[1, 1], [2, 1], [2, 2], [3, 2]], min: [1, 1], hidden: true });

export const WIDGETS: WidgetDef[] = [
  { id: "hero", title: "Te sobra / te falta", size: [4, 2], sizes: [[2, 1], [2, 2], [4, 2], [6, 3]], min: [2, 1] },
  list("pagos", "Pagos por hacer", [2, 2]),
  { id: "kpis", title: "Indicadores", size: [6, 1], sizes: [[2, 2], [3, 2], [4, 1], [6, 1]], min: [2, 1] },
  list("gasto", "¿En qué se va el dinero?"),
  list("chart", "Ingresos vs gastos"),
  list("presupuesto", "Presupuesto"),
  list("recientes", "Últimos movimientos"),
  list("cuentas", "Saldo por cuenta"),
  list("deseos", "Deseos y metas"),
  // Shown only while the Deudas page is on in Ajustes.
  list("deudas", "Deudas"),
  // One figure each, for small spots. Off until added: the Indicadores strip already shows them.
  figure("saldo", "Saldo en cuentas"),
  figure("ingresos", "Ingresos"),
  figure("gastos", "Gastos"),
  figure("apartado", "Apartado en deseos"),
];
export const widgetDef = (id: string) => WIDGETS.find(w => w.id === id)!;

const clamp = (n: number, min: number, max: number) => Math.max(min, Math.min(max, n));
const hits = (a: Slot, b: Slot) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
const sameColumns = (a: Slot, b: Slot) => a.x < b.x + b.w && b.x < a.x + a.w;
/** Top to bottom, left to right. */
export const reading = (slots: Slot[]) => [...slots].sort((a, b) => a.y - b.y || a.x - b.x);
export const rowsOf = (slots: Slot[]) => Math.max(0, ...slots.map(s => s.y + s.h));

/** Places the slots one by one: each keeps its columns, moves down off the ones already placed, then falls up. */
export function settle(order: Slot[], pinned: Slot[] = []): Slot[] {
  const placed = [...pinned];
  for (const s of order) {
    const at = (y: number) => ({ ...s, y });
    const free = (y: number) => !placed.some(p => hits(p, at(y)));
    let y = s.y;
    while (!free(y)) y++;
    while (y > 0 && free(y - 1)) y--;
    placed.push(at(y));
  }
  return placed;
}

/** Fills the grid in order, each slot in the first hole where it fits. */
export function pack(slots: Slot[], cols: number): Slot[] {
  const placed: Slot[] = [];
  for (const s of slots) {
    const w = Math.min(s.w, cols);
    for (let cell = 0; ; cell++) {
      const next = { ...s, w, x: cell % cols, y: Math.floor(cell / cols) };
      if (next.x + w <= cols && !placed.some(p => hits(p, next))) { placed.push(next); break; }
    }
  }
  return placed;
}

/** `id` dropped at a cell. The rest make room from where they were in `base`, so dragging back undoes everything. */
export function move(base: Slot[], id: string, x: number, y: number, cols: number): Slot[] {
  const from = base.find(s => s.id === id);
  if (!from) return base;
  const to = { ...from, x: clamp(x, 0, cols - from.w), y: clamp(y, 0, rowsOf(base)) };
  let others = reading(base.filter(s => s.id !== id));
  // Sideways over a neighbor of the same row: they trade places once half of it is covered.
  const right = to.x > from.x;
  const swap = to.y === from.y && to.x !== from.x && others.find(o => o.y === from.y && o.x > from.x === right
    && Math.min(to.x + to.w, o.x + o.w) - Math.max(to.x, o.x) >= o.w / 2);
  if (swap) {
    to.x = right ? swap.x + swap.w - to.w : swap.x;
    others = others.map(o => o === swap ? { ...o, x: right ? from.x : from.x + from.w - o.w } : o);
  }
  // Which widgets of its columns stay above it: moving down, the ones whose middle its bottom edge has passed.
  const above = (o: Slot) => sameColumns(o, to) && (to.y > from.y && o.y >= from.y + from.h ? to.y + to.h >= o.y + o.h / 2 : to.y > o.y + o.h / 2);
  const at = others.findLastIndex(above) + 1;
  return settle([...others.slice(0, at), to, ...others.slice(at)]);
}

/** One step with the arrow keys: the nearest cell in that direction that changes something. */
export function step(base: Slot[], id: string, dx: number, dy: number, cols: number): Slot[] {
  const s = base.find(o => o.id === id)!;
  for (let i = 1; i <= Math.max(cols, rowsOf(base)); i++) {
    const next = move(base, id, s.x + dx * i, s.y + dy * i, cols);
    const now = next.find(o => o.id === id)!;
    if (dx ? (now.x - s.x) * dx > 0 : (now.y - s.y) * dy > 0) return next;
  }
  return base;
}

/** A new size. It keeps its place, moving left only when it would not fit; the ones in the way go below. */
export function resize(base: Slot[], id: string, w: number, h: number, cols: number, min = widgetDef(id).min): Slot[] {
  const s = base.find(o => o.id === id);
  if (!s) return base;
  const [minW, minH] = min;
  const width = clamp(w, minW, cols);
  const next = { ...s, w: width, h: clamp(h, minH, MAX_ROWS), x: Math.min(s.x, cols - width) };
  return settle(reading(settle(reading(base.filter(o => o.id !== id)), [next])));
}

/** `next` holds only the slots on screen; the rest of `all` stays as it was. */
export const merge = (all: Slot[], next: Slot[]): Slot[] => all.map(s => next.find(n => n.id === s.id) ?? s);

export function toggle(layout: Layout, id: string): Layout {
  const flip = (slots: Slot[]) => slots.map(s => s.id === id ? { ...s, hidden: !s.hidden } : s);
  return { wide: flip(layout.wide), narrow: layout.narrow && flip(layout.narrow) };
}

/** The wide arrangement refitted to the narrow grid: same order, thirds and halves become halves, the rest full width.
 *  A widget left with an empty side takes the whole row. */
export function narrowed(wide: Slot[]): Slot[] {
  const order = reading(wide).map(s => ({ ...s, w: s.w === 1 ? 1 : s.w <= 3 ? 2 : NARROW }));
  const shown = pack(order.filter(s => !s.hidden), NARROW);
  const full = shown.map(s => {
    const row = { ...s, x: 0, w: NARROW };
    return s.w === 2 && !shown.some(o => o !== s && hits(o, row)) ? row : s;
  });
  const bottom = rowsOf(full);
  return [...full, ...pack(order.filter(s => s.hidden), NARROW).map(s => ({ ...s, y: s.y + bottom }))];
}

function cleaned(saved: unknown, cols: number, defs: WidgetDef[]): Slot[] {
  const seen = new Set<string>();
  const int = (v: unknown, min: number, max: number, otherwise: number) => Number.isInteger(v) && (v as number) >= min && (v as number) <= max ? v as number : otherwise;
  const kept: Slot[] = [];
  for (const s of Array.isArray(saved) ? saved : []) {
    const def = defs.find(w => w.id === s?.id);
    if (!def || seen.has(def.id)) continue;
    seen.add(def.id);
    const w = int(s.w, def.min[0], cols, Math.min(def.size[0], cols));
    kept.push({ id: def.id, hidden: !!s.hidden, w, h: int(s.h, def.min[1], MAX_ROWS, def.size[1]), x: int(s.x, 0, cols - w, 0), y: int(s.y, 0, 999, 999) });
  }
  // Widgets added in later versions go at the bottom.
  const missing = defs.filter(w => !seen.has(w.id)).map(d => ({ id: d.id, hidden: !!d.hidden, x: 0, y: 0, w: Math.min(d.size[0], cols), h: d.size[1] }));
  const bottom = Math.max(0, ...kept.filter(s => s.y < 999).map(s => s.y + s.h));
  return [...kept, ...pack(missing, cols).map(s => ({ ...s, y: s.y + bottom }))];
}

/** A saved layout, cleaned up; `own` are the widgets the user or an agent made. It has a `list` in order when an agent
 *  arranged it ({ id, hidden, w, h }), beside the narrow cells there were; 0.19 and earlier saved a bare list ({ id, hidden, span }). */
export function readLayout(saved: string | null, own: WidgetDef[] = []): Layout {
  const defs = [...WIDGETS, ...own];
  let v: any = null;
  try { v = JSON.parse(saved ?? "null"); } catch { /* default */ }
  const order = Array.isArray(v) ? v : v?.list;
  // An agent may have shown or resized something over its neighbors.
  const narrow = Array.isArray(v?.narrow) ? cleaned(v.narrow, NARROW, defs) : null;
  if (Array.isArray(order)) {
    const slots = cleaned(order.map((s: any) => s && { id: s.id, hidden: s.hidden, w: s.w ?? s.span, h: s.h }), WIDE, defs);
    return { wide: pack(slots.sort((a, b) => +a.hidden - +b.hidden), WIDE), narrow: narrow && [...settle(reading(narrow.filter(s => !s.hidden))), ...narrow.filter(s => s.hidden)] };
  }
  return { wide: cleaned(v?.wide, WIDE, defs), narrow };
}
/** The arrangement 0.19 kept in the window, with what an agent asked for before the app was opened put first.
 *  Null when the one in the database already is the user's. */
export function takeOver(old: string, saved: string | null, own: WidgetDef[] = []): Layout | null {
  const before = readLayout(old, own);
  if (saved === null) return before;
  let list: any = null;
  try { list = JSON.parse(saved)?.list; } catch { /* nothing asked for */ }
  const moved: any[] = Array.isArray(list) ? list.filter(s => s?.moved) : [];
  if (!moved.length) return null;
  const at = (id: string) => before.wide.find(s => s.id === id);
  const rest = reading(before.wide).filter(s => !moved.some(m => m.id === s.id));
  return readLayout(JSON.stringify([...moved.map(m => ({ ...m, w: m.w ?? at(m.id)?.w, h: m.h ?? at(m.id)?.h })), ...rest]), own);
}
