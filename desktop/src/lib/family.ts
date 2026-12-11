export type FamilyPayment = { kind: "personal"; accountId: number } | { kind: "external"; cardId: number };

export function familyPayment(value: string): FamilyPayment | null {
  const match = /^(personal|external):([1-9]\d*)$/.exec(value);
  if (!match) return null;
  const id = Number(match[2]);
  if (!Number.isSafeInteger(id)) return null;
  return match[1] === "personal" ? { kind: "personal", accountId: id } : { kind: "external", cardId: id };
}

export function familyMonthTotal(charges: { date: string; amount: number }[], month: string): number {
  return charges.reduce((total, charge) => charge.date.startsWith(month + "-") ? total + charge.amount : total, 0);
}
