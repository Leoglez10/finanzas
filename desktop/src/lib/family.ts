export type FamilyPayment = { kind: "personal"; accountId: number } | { kind: "external"; cardId: number };

export function familyPayment(value: string): FamilyPayment | null {
  const match = /^(personal|external):([1-9]\d*)$/.exec(value);
  if (!match) return null;
  const id = Number(match[2]);
  if (!Number.isSafeInteger(id)) return null;
  return match[1] === "personal" ? { kind: "personal", accountId: id } : { kind: "external", cardId: id };
}

export function familyPaymentKey(value: { accountId: number | null; cardId: number | null }): string {
  if (value.accountId !== null) return `personal:${value.accountId}`;
  if (value.cardId !== null) return `external:${value.cardId}`;
  return "";
}

export function familyMonthTotal(charges: { date: string; amount: number }[], month: string): number {
  return charges.reduce((total, charge) => charge.date.startsWith(month + "-") ? total + charge.amount : total, 0);
}

export const duplicateCard = "Este familiar ya tiene una tarjeta con ese alias. Puedes usarla en Gasto o Suscripción, o escribir otro alias.";

export function validateFamilyAlias(value: string, cards: readonly { id?: number; alias: string }[], exceptCardId?: number): string {
  const alias = value.trim();
  if (!alias) throw new Error("Escribe un alias para la tarjeta.");
  if (cards.some(card => (exceptCardId === undefined || card.id !== exceptCardId) && card.alias === alias)) throw new Error(duplicateCard);
  return alias;
}

/** What was paid with your own money for them and has not come back; mirrors `family_owed` in finanzas-core. */
export function familyOwed(charges: { entryId: number | null; reimbursedDate: string | null; amount: number }[]): number {
  return charges.reduce((total, c) => c.entryId !== null && !c.reimbursedDate ? total + c.amount : total, 0);
}
