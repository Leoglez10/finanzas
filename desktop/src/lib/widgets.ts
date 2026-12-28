// Widgets made by the user or an agent: the choices with their names in the app, and what each one can be combined with.
// The values are the ones of service/widgets.rs, which has the last word; a test keeps both lists the same.
import type { WidgetData, WidgetRow, WidgetSpec } from "./api";
import type { Size, WidgetDef } from "./dashboard.ts";
import { change, dayMonth, dayNumber, isoDay, money, monthKey, monthTitle, parseDay } from "./format.ts";

type Options = Record<string, string>;
export const SOURCES: Options = { movements: "Movimientos", budget: "Presupuesto", accounts: "Saldos de cuentas", netWorth: "Patrimonio", upcoming: "Próximos pagos", subscriptions: "Suscripciones", wishes: "Deseos y metas", debts: "Deudas", family: "Familia", installments: "Compras a meses", note: "Nota escrita" };
export const COMPONENTS: Options = { figure: "Número", list: "Lista", table: "Tabla", bars: "Barras", columns: "Columnas", line: "Línea", donut: "Dona", progress: "Avance", ring: "Anillo", gauge: "Medidor", stack: "Barra apilada", heatmap: "Mapa de calor", text: "Texto" };
export const PERIODS: Options = { screen: "El de Resumen", today: "Hoy", yesterday: "Ayer", thisWeek: "Esta semana", lastWeek: "Semana pasada", thisFortnight: "Esta quincena", lastFortnight: "Quincena pasada", thisMonth: "Este mes", lastMonth: "Mes pasado", last3Months: "Últimos 3 meses", last6Months: "Últimos 6 meses", last12Months: "Últimos 12 meses", thisYear: "Este año", lastYear: "Año pasado", last7Days: "Últimos 7 días", last30Days: "Últimos 30 días", last90Days: "Últimos 90 días", all: "Desde el principio", custom: "Fechas a elegir" };
export const KINDS: Options = { expenses: "Gastos", income: "Ingresos", net: "Neto" };
export const GROUPS: Options = { none: "Sin agrupar", category: "Categoría", categoryGroup: "Grupo de categorías", payee: "Comercio", product: "Producto", account: "Cuenta", shop: "Tienda", day: "Día", week: "Semana", month: "Mes", year: "Año", weekday: "Día de la semana" };
export const MEASURES: Options = { sum: "Suma", count: "Cuántos", average: "Promedio por movimiento", perDay: "Promedio al día", perMonth: "Promedio al mes", biggest: "El más grande", projected: "A este ritmo" };
export const SHOWS: Options = { auto: "Lo principal", whole: "Completo", left: "Lo que falta", available: "Disponible", noInterest: "Para no generar intereses", minimum: "Pago mínimo", statement: "Saldo al corte", monthly: "Al mes", yearly: "Al año" };
/** What each source can show besides its main figure; the same as `shows` in Rust. */
const SHOWN: Record<string, string[]> = { debts: ["whole", "available", "noInterest", "minimum", "statement"], budget: ["left", "whole"], wishes: ["left", "whole"], installments: ["whole", "monthly"], upcoming: ["whole"], subscriptions: ["yearly"] };
export const showsOf = (source: string) => ["auto", ...SHOWN[source] ?? []];
export const SORTS: Options = { auto: "Automático", most: "De mayor a menor", least: "De menor a mayor", name: "Por nombre", newest: "Más reciente primero", oldest: "Más antiguo primero", change: "Lo que más subió" };
export const GOAL_KINDS: Options = { limit: "No pasar de", target: "Llegar a" };
export const COLORS: Options = { auto: "Automático", brand: "El de la app", green: "Verde", red: "Rojo", amber: "Ámbar", violet: "Violeta", blue: "Azul", pink: "Rosa", cyan: "Cian", gray: "Gris" };
export const BACKGROUNDS: Options = { plain: "Normal", soft: "Suave", solid: "Color" };
export const LINKS: Options = { auto: "La de sus datos", none: "Ninguna", movimientos: "Movimientos", presupuesto: "Presupuesto", proximos: "Próximos", suscripciones: "Suscripciones", calendario: "Calendario", deseos: "Deseos", deudas: "Deudas", reportes: "Reportes", tarjetas: "Tarjetas", apartados: "Apartados", familia: "Familia" };
export const ICONS = ["home", "users", "list", "pie", "cal", "plane", "star", "shield", "gift", "card", "bank", "clock", "repeat", "bell", "archive", "moon", "cash", "piggy", "house", "car", "wallet", "alert", "chart", "bolt", "store", "basket", "bag", "package", "coffee", "fork", "fuel", "bus", "pill", "gym", "scissors", "shirt", "laptop", "gamepad", "ticket", "tv", "wifi", "book", "paw", "briefcase", "handshake"];

export const DEFAULTS: WidgetSpec = {
  title: "", source: "movements", component: "figure", period: "screen", start: null, end: null, days: 30, kind: "expenses", categories: [], accounts: [], text: "", shop: null, min: null, max: null, includeOffBudget: false, exceptCategories: [], exceptAccounts: [], exceptText: "", weekdays: [],
  show: "auto", running: false, group: "none", measure: "sum", sort: "auto", limit: null, compare: false, goal: null, goalKind: "limit",
  note: "", icon: null, color: "auto", tint: null, caption: "", center: false, showLogo: false, background: "plain", showTitle: true, showTotal: true, showIcons: true, showShare: false, decimals: true, dense: false, link: "auto", width: null, height: null,
};
/** Starting points; everything can be changed afterwards. */
export const TEMPLATES: { name: string; icon: string; spec: Partial<WidgetSpec> }[] = [
  { name: "Cuánto gasto", icon: "cash", spec: { title: "Gastos", component: "figure", compare: true } },
  { name: "Un límite", icon: "shield", spec: { title: "Mi límite", component: "progress", goal: 500000, color: "brand" } },
  { name: "Mes a mes", icon: "chart", spec: { title: "Gasto por mes", component: "columns", group: "month", period: "last6Months" } },
  { name: "Dónde compro", icon: "store", spec: { title: "Dónde gasto más", component: "bars", group: "payee", limit: 6 } },
  { name: "Reparto", icon: "pie", spec: { title: "Gasto por categoría", component: "donut", group: "category", limit: 6, showShare: true } },
  { name: "Lo que viene", icon: "clock", spec: { title: "Próximos 15 días", source: "upcoming", component: "list", days: 15 } },
  { name: "Mis metas", icon: "star", spec: { title: "Mis metas", source: "wishes", component: "progress" } },
  { name: "Mi tarjeta", icon: "card", spec: { title: "Mi tarjeta", source: "debts", component: "donut", showShare: true, width: 3, height: 2 } },
  { name: "A este ritmo", icon: "bolt", spec: { title: "A este ritmo gastaré", component: "figure", measure: "projected", period: "thisMonth" } },
  { name: "Qué subió", icon: "alert", spec: { title: "Lo que más subió", component: "bars", group: "category", sort: "change", compare: true, limit: 6 } },
  { name: "Una nota", icon: "edit", spec: { title: "Nota", source: "note", component: "text", note: "Escribe aquí" } },
];

const DATED = ["day", "week", "month", "year"];
const TARGETS = ["budget", "wishes", "debts", "installments"];
export const METERS = ["progress", "ring", "gauge"];
/** Whether a meter has something to be measured by without a goal of its own. */
const targeted = (s: WidgetSpec) => TARGETS.includes(s.source) && s.show === "auto" || s.source === "debts" && s.show === "whole";
export const groupsOf = (source: string) => source === "movements" ? Object.keys(GROUPS) : source === "netWorth" ? ["none", ...DATED] : ["none"];
export const componentsOf = (source: string) => Object.keys(COMPONENTS).filter(c => (c === "text") === (source === "note") && (c !== "line" || source === "movements" || source === "netWorth") && (c !== "heatmap" || source === "movements"));
/** A goal is in what the widget measures: pesos in cents, or a number of movements. Switching between them keeps the figure. */
export function regoal(before: WidgetSpec, after: WidgetSpec): WidgetSpec {
  const counted = before.measure === "count", counts = after.measure === "count";
  if (after.goal === null || counted === counts) return after;
  return { ...after, goal: counts ? Math.max(1, Math.round(after.goal / 100)) : after.goal * 100 };
}
/** Changes only what the new source, component or group does not allow, so the form never holds a widget that cannot be drawn. */
export function fit(spec: WidgetSpec): WidgetSpec {
  const s = { ...spec };
  const components = componentsOf(s.source);
  if (!components.includes(s.component)) s.component = s.source === "note" ? "text" : s.source === "netWorth" ? "line" : components.includes("list") ? "list" : components[0];
  if (!groupsOf(s.source).includes(s.group)) s.group = "none";
  if (!showsOf(s.source).includes(s.show)) s.show = "auto";
  if (s.source !== "movements") s.measure = "sum";
  if (s.source === "movements") {
    if (s.component === "heatmap") s.group = "day";
    if (s.component === "line" && !DATED.includes(s.group)) s.group = "month";
    if (s.group === "none" && ["bars", "donut", "stack"].includes(s.component)) s.group = "category";
    if (s.group === "none" && s.component === "columns") s.group = "month";
  }
  if (s.source !== "movements" || !DATED.includes(s.group) || !["sum", "count"].includes(s.measure)) s.running = false;
  if (s.sort === "change") { if (s.source !== "movements" || s.group === "none" || DATED.includes(s.group)) s.sort = "auto"; else s.compare = true; }
  if (METERS.includes(s.component) && s.goal === null && !targeted(s)) s.goal = s.measure === "count" ? 10 : 500000;
  if (s.period === "custom") { const today = isoDay(new Date()); s.start ??= `${today.slice(0, 8)}01`; s.end ??= today; if (s.start > s.end) s.end = s.start; }
  return s;
}

const SHAPE: Record<string, { size: Size; sizes: Size[]; min: Size }> = {
  figure: { size: [2, 1], sizes: [[1, 1], [2, 1], [2, 2], [3, 2]], min: [1, 1] },
  progress: { size: [2, 2], sizes: [[2, 1], [2, 2], [3, 2], [6, 2]], min: [2, 1] },
  ring: { size: [2, 2], sizes: [[2, 2], [3, 2], [3, 3]], min: [1, 2] },
  gauge: { size: [2, 2], sizes: [[2, 2], [3, 2], [3, 3]], min: [2, 2] },
  stack: { size: [3, 2], sizes: [[2, 2], [3, 2], [6, 2]], min: [2, 1] },
  heatmap: { size: [3, 2], sizes: [[2, 2], [3, 2], [6, 2]], min: [2, 2] },
  text: { size: [2, 2], sizes: [[2, 1], [2, 2], [3, 3], [6, 2]], min: [1, 1] },
  other: { size: [3, 3], sizes: [[2, 2], [3, 3], [4, 4], [6, 4]], min: [2, 2] },
};
export const ownId = (id: number) => `w${id}`;
/** How the grid sees it. */
export function ownDef(id: number, spec: WidgetSpec): WidgetDef {
  const shape = SHAPE[spec.component] ?? SHAPE.other;
  const size: Size = [Math.max(shape.min[0], spec.width ?? shape.size[0]), Math.max(shape.min[1], spec.height ?? shape.size[1])];
  return { ...shape, id: ownId(id), title: spec.title, size };
}

const TOKENS: Record<string, string> = { brand: "--brand", green: "--income", red: "--expense", amber: "--warn", violet: "--violet", blue: "--c-vivienda", pink: "--c-alimentacion", cyan: "--c-salud", gray: "--muted" };
/** An exact color is moved a little towards the theme, so a dark one still reads on a dark card. */
export const tokenOf = (color: string) => color.startsWith("#") ? `light-dark(color-mix(in oklab, ${color} 88%, black), color-mix(in oklab, ${color} 72%, white))` : `var(${TOKENS[color] ?? "--brand"})`;
const WHEEL = ["blue", "amber", "violet", "cyan", "pink", "green", "brand", "gray"];
/** The color of a row beside others: its own when the widget has none, otherwise lighter shades of the chosen one. */
export const shade = (color: string, index: number) => color === "auto" ? tokenOf(WHEEL[index % WHEEL.length]) : `color-mix(in srgb, ${tokenOf(color)} ${Math.max(28, 100 - index * 16)}%, var(--surface))`;

/** "dic", "7 dic" or "2026" for a point in time; other rows keep their name. */
export function labelOf(spec: Pick<WidgetSpec, "group" | "source">, row: Pick<WidgetRow, "label" | "key">, long = false): string {
  if (!/^\d{4}-\d\d-\d\d$/.test(row.key)) return spec.group === "weekday" && !long ? row.label.slice(0, 3) : row.label;
  const d = parseDay(row.key), day = `${+dayNumber(d)} ${dayMonth(d)}`;
  if (spec.group === "year") return String(d.getFullYear());
  if (spec.group === "month") return long ? monthTitle(monthKey(d)) : dayMonth(d);
  return long && spec.group === "week" ? `Semana del ${day}` : day;
}
export function periodText(spec: WidgetSpec, data: WidgetData): string {
  if (spec.caption) return spec.caption;
  if (spec.show !== "auto") return SHOWS[spec.show];
  if (spec.source === "installments") return METERS.includes(spec.component) ? "Ya pagado" : "Por pagar";
  if (spec.source === "upcoming") return `Próximos ${spec.days} días`;
  if (!data.start || !data.end) return "";
  if (spec.period !== "screen" && spec.period !== "custom") return PERIODS[spec.period];
  const day = (iso: string) => { const d = parseDay(iso); return `${+dayNumber(d)} ${dayMonth(d)}`; };
  const month = (iso: string) => monthTitle(monthKey(parseDay(iso)));
  if (data.start.endsWith("-01") && month(data.start) === month(data.end) && spec.period === "screen") return month(data.start);
  return `${day(data.start)} – ${day(data.end)}`;
}

/** Screen a click on the widget, or on one of its rows, opens; null when there is none. */
export function routeOf(spec: WidgetSpec, data: WidgetData, row?: WidgetRow): string | null {
  if (spec.link === "none") return null;
  if (row?.entryId) return `movimientos?ver=${row.entryId}`;
  if (row && spec.source === "family") return `familia?familiar=${row.key}`;
  if (row && spec.source === "accounts") return `cuenta-${row.accountId}`;
  const screens: Record<string, string> = { budget: "presupuesto", accounts: "movimientos", netWorth: "reportes", upcoming: "proximos", subscriptions: "suscripciones", wishes: "deseos", debts: "tarjetas", installments: "tarjetas", family: "familia" };
  if (spec.link !== "auto" && !row) return spec.link;
  if (spec.source === "note") return null;
  if (spec.source !== "movements") return screens[spec.source];
  const q = new URLSearchParams();
  let from = data.start, to = data.end;
  if (row && DATED.includes(spec.group)) {
    const d = parseDay(row.key);
    const last = { day: d, week: new Date(d.getFullYear(), d.getMonth(), d.getDate() + 6), month: new Date(d.getFullYear(), d.getMonth() + 1, 0), year: new Date(d.getFullYear(), 11, 31) }[spec.group as "day"]!;
    from = row.key; to = isoDay(last);
  }
  if (from && to) { q.set("desde", from); q.set("hasta", to); }
  if (spec.kind !== "net") q.set("tipo", spec.kind === "income" ? "ingresos" : "gastos");
  const category = row?.categoryId ?? (spec.categories.length === 1 ? spec.categories[0] : null);
  if (category) q.set("categoria", String(category));
  const text = row && ["payee", "product"].includes(spec.group) && row.key !== "0" ? row.label : spec.text;
  if (text) q.set("q", text);
  const account = row?.accountId ?? (spec.accounts.length === 1 ? spec.accounts[0] : null);
  return `${account ? `cuenta-${account}` : "movimientos"}?${q}`;
}
/** An amount as the widget writes it: money, whole money or a count. */
export function amountOf(spec: Pick<WidgetSpec, "measure" | "decimals">, n: number, sign = false): string {
  if (spec.measure === "count") return n.toLocaleString("es-MX");
  return spec.decimals ? money(n, sign) : money(Math.round(n / 100) * 100, sign).slice(0, -3);
}
/** "+12.0% vs el periodo anterior". */
export function comparison(data: WidgetData): string {
  if (data.previous === null) return "";
  if (data.previous === 0) return data.value ? "Antes no había nada" : "Igual que antes";
  return change((data.value - data.previous) / Math.abs(data.previous), 0, "el periodo anterior");
}
/** "+$200.00" against the period before, for a row; empty when the widget does not compare. */
export function moved(spec: Pick<WidgetSpec, "measure" | "decimals">, row: Pick<WidgetRow, "value" | "previous">): string {
  if (row.previous === null) return "";
  const by = row.value - row.previous;
  return by === 0 ? "Igual" : `${by > 0 ? "+" : "−"}${amountOf(spec, Math.abs(by))}`;
}
/** How a value stands against its goal: the share to draw, what to say and in which color. */
export function standing(spec: WidgetSpec, value: number, goal: number): { share: number; text: string; color: string } {
  const share = Math.max(0, Math.min(100, value / goal * 100)), left = amountOf(spec, Math.abs(goal - value)), own = tokenOf(spec.color);
  if (spec.goalKind === "target" || spec.goal === null && ["wishes", "installments"].includes(spec.source)) return value >= goal ? { share, text: "Meta alcanzada", color: "var(--income)" } : { share, text: `Faltan ${left}`, color: own };
  if (value > goal) return { share, text: `Te pasaste ${left}`, color: "var(--expense)" };
  return { share, text: `Quedan ${left}`, color: share > 85 ? "var(--warn)" : own };
}
