// What each kind of row shows when it is clicked. Editing is always its own button (the pencil, or "Editar" inside).
import type { EntryRow, Frequency, Recurrence, ScheduleView, UpcomingItem } from "./api";
import { openDetail, openEntry, openHelp, openSchedule, type Detail, type Helped } from "./dialogs.svelte";
import { daysBetween, money, parseDay } from "./format";
import { helpText, myPart } from "./help";
import { markOf, SHOPS, type Mark } from "./marks";

const EVERY: Record<Frequency, [string, string]> = { daily: ["Cada día", "días"], weekly: ["Cada semana", "semanas"], monthly: ["Cada mes", "meses"], yearly: ["Cada año", "años"] };
export const every = (frequency: Frequency, interval = 1) => interval === 1 ? EVERY[frequency][0] : `Cada ${interval} ${EVERY[frequency][1]}`;
export const repeats = (r: Recurrence | null | undefined) => !r ? null : r.endDate === r.start ? "Una sola vez" : every(r.frequency, r.interval);
/** "viernes, 11 de diciembre", with the year when it is not this one. */
export const longDate = (iso: string, today: Date) => { const d = parseDay(iso); return d.toLocaleDateString("es-MX", { weekday: "long", day: "numeric", month: "long", ...(d.getFullYear() === today.getFullYear() ? {} : { year: "numeric" }) }); };
export const inDays = (n: number) => n === 0 ? "hoy" : n === 1 ? "mañana" : `en ${n} días`;
export const late = (n: number) => `Venció hace ${n} día${n === 1 ? "" : "s"}`;
export const dueChip = (iso: string | null, today: Date, verb: string): Detail["chip"] => {
  if (!iso) return null;
  const n = daysBetween(today, parseDay(iso));
  return n < 0 ? { text: late(-n), tone: "warn" } : { text: `${verb} ${inDays(n)}` };
};
export const recording = (auto: boolean | undefined) => auto ? "Se anota solo en su fecha" : "Lo confirmas tú";

export const entryKind = (r: EntryRow) => r.amount < 0 ? "gasto" as const : "ingreso" as const;
export const entryMark = (r: EntryRow): Mark => r.transferAccountId !== null ? { icon: "repeat" } : markOf({ name: r.payeeName, category: r.categoryName, shop: r.shownShop, amount: r.amount });
export function showEntry(r: EntryRow, today: Date, goal?: string) {
  const out = r.amount < 0, transfer = r.transferAccountId !== null;
  openDetail({
    name: transfer ? "Transferencia" : r.payeeName ?? "Sin comercio", mark: entryMark(r), cents: r.amount, signed: true,
    facts: [
      ["Fecha", longDate(r.date, today)],
      ...(transfer ? [["De", out ? r.accountName : r.transferAccount], ["A", out ? r.transferAccount : r.accountName]] as Detail["facts"] : [[out ? "Sale de" : "Entra a", r.accountName ?? "Sin cuenta"]] as Detail["facts"]),
      ["Categoría", r.categoryName ?? (transfer ? null : "Sin categoría")],
      ["Meta", goal],
      ["Producto", r.product],
      ["Tienda", r.shownShop && SHOPS[r.shownShop].label],
      ["Nota", r.notes],
    ],
    actions: [{ label: "Editar", icon: "edit", run: () => openEntry(entryKind(r), r) }],
  });
}

const whoPays = (item: Helped) => ({ label: "Quién lo paga", icon: "users", run: () => openHelp(item) });
/** An upcoming payment; `view` is its schedule (family ones have none and are edited in Familia). */
export function showUpcoming(u: UpcomingItem, view: ScheduleView | undefined, today: Date, actions: Detail["actions"]) {
  openDetail({
    name: u.name, mark: markOf({ name: u.name, fallback: "repeat" }), cents: u.amount, signed: true, chip: dueChip(u.date, today, u.amount < 0 ? "Se paga" : "Llega"),
    facts: [
      ["Fecha", longDate(u.date, today)],
      ["Se repite", repeats(view?.schedule.recurrence)],
      ["Quién lo paga", u.help && (u.mine ? helpText(u.help, -u.mine) : u.help.name)],
      [u.amount < 0 ? "Sale de" : "Entra a", !(u.help && !u.mine) && (u.account ?? "Sin cuenta")],
      ["Saldo después", !(u.help && !u.mine) && u.projectedBalance !== null && money(u.projectedBalance)],
      ["Registro", recording(u.autoPost)],
    ],
    actions: [...(u.amount < 0 && u.familyMemberId === undefined ? [whoPays({ target: { kind: "schedule", id: u.scheduleId }, name: u.name, total: -u.amount, help: u.help })] : []), ...actions],
  });
}
export function showSchedule(v: ScheduleView, today: Date) {
  const s = v.schedule;
  openDetail({
    name: s.name, mark: markOf({ name: s.name, fallback: "repeat" }), cents: s.amount, signed: true, chip: s.completed ? { text: "Terminado" } : dueChip(v.nextDate, today, s.amount < 0 ? "Se paga" : "Llega"),
    facts: [
      ["Próxima fecha", !s.completed && v.nextDate && longDate(v.nextDate, today)],
      ["Se repite", repeats(s.recurrence)],
      ["Quién lo paga", v.help && (myPart(-s.amount, v.help) ? helpText(v.help, myPart(-s.amount, v.help)) : v.help.name)],
      [s.amount < 0 ? "Sale de" : "Entra a", !(v.help && !myPart(-s.amount, v.help)) && (v.account ?? "Sin cuenta")],
      ["Comercio", v.payee !== s.name && v.payee],
      ["Registro", !s.completed && recording(s.autoPost)],
    ],
    actions: [...(s.amount < 0 && !s.completed ? [whoPays({ target: { kind: "schedule", id: s.id }, name: s.name, total: -s.amount, help: v.help })] : []), { label: "Editar", icon: "edit", run: () => openSchedule(v) }],
  });
}

/** `use:opens`: a click anywhere on the row runs `run`, except on its other controls. The name (.edit-name) is its keyboard button. */
export function opens(row: HTMLElement, run: (row: HTMLElement) => unknown) {
  row.classList.add("opens");
  const click = (e: MouseEvent) => {
    const hit = (e.target as Element).closest("button, a, input, select, [data-edit]");
    if (!hit || hit.classList.contains("edit-name")) void run(row);
  };
  row.addEventListener("click", click);
  return { update(next: typeof run) { run = next; }, destroy() { row.removeEventListener("click", click); } };
}
