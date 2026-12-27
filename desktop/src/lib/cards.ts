// What each card on the Tarjetas screen is and what it was charged with. Pure, so it is tested without the app.
import { norm } from "./quick-parse.ts";

export type AccountKind = "credit" | "credit-pending" | "debit" | "wallet" | "hidden" | "other";

/** `debit` is the stored mark: last four digits, "hidden", or nothing (detected from the account). */
export function accountKind(
  account: { name: string; icon: string | null; offBudget: boolean }, isCredit: boolean, debit: string | undefined,
): AccountKind {
  if (isCredit) return "credit";
  if (debit === "hidden") return "hidden";
  if (debit) return "debit";
  if (account.icon === "cash" || account.icon === "wallet" || /cartera|efectivo/i.test(account.name)) return "wallet";
  if (account.offBudget || (account.icon && account.icon !== "bank" && account.icon !== "card")) return "other";
  return /cr[eé]dito|\btdc\b/i.test(account.name) ? "credit-pending" : "debit";
}

/** External charges carry no card id: the label is the card alias, unique per family member. */
export function familyCardItems<S extends { cardId: number | null }, C extends { entryId: number | null; paymentLabel: string }>(
  card: { id: number; alias: string }, details: { subscriptions: S[]; charges: C[] },
) {
  return {
    subscriptions: details.subscriptions.filter(s => s.cardId === card.id),
    charges: details.charges.filter(c => c.entryId === null && c.paymentLabel === card.alias),
  };
}

/** `subscriptions` follows the Suscripciones page (`subscriptions` in finanzas-core): active payments that repeat, never income. */
type Repeats = { amount: number; accountId: number | null; completed: boolean; recurrence: { start: string; endDate: string | null } | null };
export function personalCardItems<S extends { schedule: Repeats }, E extends { amount: number }>(
  accountId: number, schedules: S[], entries: E[],
) {
  return {
    subscriptions: schedules.filter(({ schedule: s }) => s.accountId === accountId && !s.completed && s.amount < 0 && s.recurrence !== null && s.recurrence.endDate !== s.recurrence.start),
    charges: entries.filter(e => e.amount < 0),
  };
}

// The color of each bank's real card, dark enough for white text. The first match wins.
const BANKS: [RegExp, string][] = [
  [/\bnu(bank)?\b/, "#820AD1"], [/\b(bbva|bancomer)\b/, "#004481"], [/\bsantander\b/, "#CC0000"], [/\bbanorte\b/, "#C8102E"],
  [/\bhsbc\b/, "#2B2B2B"], [/\b(citi)?banamex\b/, "#04538A"], [/\bscotiabank\b/, "#C20E1A"], [/\binbursa\b/, "#003A70"],
  [/\bazteca\b/, "#00693C"], [/\b(amex|american express)\b/, "#016FD0"], [/\bmercado ?pago\b/, "#006FA8"], [/\brappi\w*\b/, "#C7350F"],
  [/\bhey\b/, "#1A1A1A"], [/\bbanregio\b/, "#B84A00"], [/\bklar\b/, "#1F1F1F"], [/\buala\b/, "#2F4BD8"], [/\bstori\b/, "#00705A"],
];
/** What the plastic is painted with: its bank's color, else the one chosen for the account (darkened), else graphite. */
export function plasticColor(name: string, chosen: string | null): string {
  const bank = BANKS.find(([re]) => re.test(norm(name)))?.[1];
  return bank ?? (chosen ? `color-mix(in oklab, ${chosen} 62%, black)` : "var(--plastic)");
}
