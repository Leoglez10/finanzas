import { parseCents } from "./quick-parse.ts";
import type { FamilyShare, FamilySplit } from "./api";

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

/** What the split form holds: your part, the others' parts by member and your category. */
export interface SplitForm { mine: string; others: Record<number, string>; categoryId: string }
export const emptySplit = (): SplitForm => ({ mine: "", others: {}, categoryId: "" });

export function splitForm(value: FamilySplit): SplitForm {
  const text = (cents: number) => (cents / 100).toFixed(2);
  return {
    mine: text(value.shares.find(s => s.memberId === null)?.amount ?? 0).replace(/^0\.00$/, ""),
    others: Object.fromEntries(value.shares.flatMap(s => s.memberId === null ? [] : [[s.memberId, text(s.amount)]])),
    categoryId: value.categoryId === null ? "" : String(value.categoryId),
  };
}

/** Empty parts are left out. Throws a message for the user when the parts are wrong or exceed `total`. */
export function parseSplit(form: SplitForm, payerId: number, total: number): FamilySplit {
  const parts: [number | null, string][] = [[null, form.mine], ...Object.entries(form.others).map(([id, v]): [number, string] => [Number(id), v])];
  const shares: FamilyShare[] = [];
  for (const [memberId, raw] of parts) {
    if (!raw.trim() || memberId === payerId) continue;
    const amount = parseCents(raw);
    if (amount === null || amount < 0) throw new Error("Escribe importes válidos en el reparto.");
    if (amount > 0) shares.push({ memberId, amount });
  }
  if (shares.reduce((sum, s) => sum + s.amount, 0) > total) throw new Error("El reparto suma más que el importe.");
  const mine = shares.some(s => s.memberId === null);
  return { categoryId: mine && form.categoryId ? Number(form.categoryId) : null, shares };
}
