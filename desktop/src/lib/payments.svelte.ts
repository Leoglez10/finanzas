// "Did you pay it?": asks when the app opens, when its window comes back and from a notification.
import * as api from "./api";
import { app, refresh } from "./app.svelte";
import { isoDay, money } from "./format";
import { paymentKey, SNOOZE_MS, toAsk } from "./payments";
import { remember } from "./undo.svelte";

/** `editing` is the payment whose details are being written. */
export const paymentDialog = $state({ open: false, items: [] as api.UpcomingItem[], editing: null as api.UpcomingItem | null });
// ponytail: kept in memory, so opening the app again asks again, which is what was wanted.
const snoozed = new Map<string, number>();
export const snooze = (u: api.UpcomingItem) => { snoozed.set(paymentKey(u), Date.now() + SNOOZE_MS); };

export async function askPayments(force = false) {
  if (!app.version || paymentDialog.open || document.querySelector("dialog[open]")) return;
  try {
    const items = toAsk(await api.pendingPayments(force), snoozed, Date.now(), force);
    if (items.length && !document.querySelector("dialog[open]")) Object.assign(paymentDialog, { open: true, items, editing: null });
  } catch (e) { console.error(e); }
}
/** Opens the question for one payment, straight on its details. */
export function openPayment(u: api.UpcomingItem) { Object.assign(paymentDialog, { open: true, items: [u], editing: u }); }

export function rememberPosted(p: api.Posted) {
  const amount = p.entry ? p.entry.amount : -(p.charge?.amount ?? 0);
  remember(`Registrado: ${p.before.name} ${money(amount, true)}`, async () => {
    if (p.entry) await api.deleteEntry(p.entry.id);
    else if (p.charge && p.memberId !== null) await api.deleteFamilyCharge(p.memberId, p.charge.id);
    await api.restoreSchedule(p.before);
    await refresh();
  });
}
/** Records the payment as it was planned, today, or with the given details. */
export async function pay(u: api.UpcomingItem, paid: api.Paid = { occurrence: u.date, date: isoDay(app.today) }) {
  rememberPosted(await api.postSchedule(u.scheduleId, paid));
  await refresh();
}
