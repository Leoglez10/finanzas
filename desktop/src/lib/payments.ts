// Pure rules of the "did you pay it?" question; payments.svelte.ts holds its state.
import type { Paid, UpcomingItem } from "./api";
import { familyPayment } from "./family.ts";
import { parseCents } from "./quick-parse.ts";

/** "Todavía no" keeps quiet for a while, then the question comes back. */
export const SNOOZE_MS = 4 * 60 * 60 * 1000;
export const paymentKey = (u: { scheduleId: number; date: string }) => `${u.scheduleId}:${u.date}`;

/** Which payments to ask about at `now`; `force` ignores "Todavía no" (the user came from a notification). */
export function toAsk<T extends { scheduleId: number; date: string }>(items: T[], snoozed: Map<string, number>, now: number, force = false): T[] {
  return items.filter(u => force || (snoozed.get(paymentKey(u)) ?? 0) <= now);
}

/** Turns the form into what gets recorded; throws the message to show. `source` is "personal:1" or "external:2". */
export function paidWith(item: Pick<UpcomingItem, "date">, form: { amount: string; date: string; source: string }): Paid {
  const amount = parseCents(form.amount);
  if (!amount || amount < 0) throw new Error("Escribe un monto mayor a cero, por ejemplo 1,250.50");
  const source = familyPayment(form.source);
  if (!source) throw new Error("Elige de dónde salió el dinero");
  if (!form.date) throw new Error("Elige la fecha");
  return { occurrence: item.date, amount, date: form.date, accountId: source.kind === "personal" ? source.accountId : null, cardId: source.kind === "external" ? source.cardId : null };
}
/** Whether the money's origin has to be asked: it is not known, or someone else pays it all. */
export const asksSource = (u: { accountId: number | null; amount: number; mine: number }) => u.accountId === null || (u.amount < 0 && u.mine === 0);
