// What each card on the Tarjetas screen is and what it was charged with. Pure, so it is tested without the app.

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

export function personalCardItems<S extends { schedule: { accountId: number | null; completed: boolean } }, E extends { amount: number }>(
  accountId: number, schedules: S[], entries: E[],
) {
  return {
    subscriptions: schedules.filter(s => s.schedule.accountId === accountId && !s.schedule.completed),
    charges: entries.filter(e => e.amount < 0),
  };
}
