import { test } from "node:test";
import { ACCOUNT_TYPES, accountType } from "../src/lib/accounts.ts";
import assert from "node:assert/strict";
import { accountKind, familyCardItems, personalCardItems, plasticColor } from "../src/lib/cards.ts";

test("family card lists only its own external charges and subscriptions", () => {
  const items = familyCardItems({ id: 1, alias: "Azul" }, {
    subscriptions: [{ id: 1, name: "Netflix", cardId: 1 }, { id: 2, name: "Gym", cardId: 2 }],
    charges: [
      { id: 1, name: "Cine", entryId: null, paymentLabel: "Azul" },
      { id: 2, name: "Mine", entryId: 9, paymentLabel: "Azul" },
      { id: 3, name: "Other", entryId: null, paymentLabel: "Roja" },
    ],
  });
  assert.deepEqual(items.subscriptions.map(s => s.name), ["Netflix"]);
  assert.deepEqual(items.charges.map(c => c.name), ["Cine"]);
});

test("personal card lists its active schedules and outflows", () => {
  const schedule = (name: string, accountId: number, completed: boolean) => ({ schedule: { name, accountId, completed } });
  const items = personalCardItems(5,
    [schedule("Spotify", 5, false), schedule("Old", 5, true), schedule("Rent", 6, false)],
    [{ id: 1, amount: -100 }, { id: 2, amount: 500 }]);
  assert.deepEqual(items.subscriptions.map(s => s.schedule.name), ["Spotify"]);
  assert.deepEqual(items.charges.map(c => c.id), [1]);
});

test("existing accounts are sorted into cards, wallet and the rest", () => {
  const account = (name: string, icon: string | null = null, offBudget = false) => ({ name, icon, offBudget });
  assert.equal(accountKind(account("BBVA Leo"), false, undefined), "debit");
  assert.equal(accountKind(account("Nu Leo Credito"), false, undefined), "credit-pending");
  assert.equal(accountKind(account("Nu Leo Credito"), false, "1234"), "debit");
  assert.equal(accountKind(account("Plata"), true, undefined), "credit");
  assert.equal(accountKind(account("Cartera"), false, undefined), "wallet");
  assert.equal(accountKind(account("Billetes", "cash"), false, undefined), "wallet");
  assert.equal(accountKind(account("CETES", "chart"), false, undefined), "other");
  assert.equal(accountKind(account("Fondo", null, true), false, undefined), "other");
  assert.equal(accountKind(account("BBVA Leo"), false, "hidden"), "hidden");
});

test("every account type lands where its name says", () => {
  const expected = { debit: "debit", credit: "credit", cash: "wallet", savings: "other", investment: "other", loan: "other", other: "other" };
  assert.deepEqual(Object.fromEntries(ACCOUNT_TYPES.map(t => {
    const account = { name: "Cuenta", icon: t.icon ?? "star", offBudget: t.offBudget };
    return [t.id, accountKind(account, t.id === "credit", undefined)];
  })), expected);
});

test("the edit dialog reads back the type an account was created with", () => {
  for (const t of ACCOUNT_TYPES) {
    const account = { name: "Cuenta", icon: t.icon ?? "star", offBudget: t.offBudget };
    assert.equal(accountType(account, t.id === "credit", undefined), t.id);
  }
});

test("a card is painted like its bank's, then with the chosen color, then graphite", () => {
  assert.equal(plasticColor("Nu Leo Credito", "#3B82F6"), "#820AD1");
  assert.match(plasticColor("Nubes", "#3B82F6"), /#3B82F6/);
  assert.equal(plasticColor("Tarjeta", null), "var(--plastic)");
});
