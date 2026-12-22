import test from "node:test";
import assert from "node:assert/strict";
import { emptySplit, familyPayment, familyPaymentKey, familyMonthTotal, parseSplit, splitForm, validateFamilyAlias } from "../src/lib/family.ts";

test("same numeric id remains distinct across personal and external payment menus", () => {
  assert.deepEqual(familyPayment("personal:2"), { kind: "personal", accountId: 2 });
  assert.deepEqual(familyPayment("external:2"), { kind: "external", cardId: 2 });
  assert.equal(familyPayment(""), null);
  assert.equal(familyPayment("external:0"), null);
});

test("subscription editing restores the exact payment source, not just its numeric id", () => {
  assert.equal(familyPaymentKey({ accountId: 3, cardId: null }), "personal:3");
  assert.equal(familyPaymentKey({ accountId: null, cardId: 3 }), "external:3");
  assert.equal(familyPaymentKey({ accountId: null, cardId: null }), "");
});

test("the family monthly total includes both payment methods and only the selected month", () => {
  assert.equal(familyMonthTotal([
    { date: "2026-12-01", amount: 19_900 },
    { date: "2026-12-31", amount: 9_900 },
    { date: "2027-01-01", amount: 9_900 },
    { date: "2026-11-30", amount: 1_000 },
  ], "2026-12"), 29_800);
});

test("card aliases are trimmed and unique within the selected family member", () => {
  assert.equal(validateFamilyAlias(" Banco ", []), "Banco");
  assert.throws(() => validateFamilyAlias(" Banco ", [{ alias: "Banco" }]), /ya tiene una tarjeta/);
  assert.equal(validateFamilyAlias(" Banco ", [{ id: 7, alias: "Banco" }], 7), "Banco");
  assert.throws(() => validateFamilyAlias(" Banco ", [{ id: 8, alias: "Banco" }], 7), /ya tiene una tarjeta/);
  assert.throws(() => validateFamilyAlias("  ", []), /Escribe un alias/);
});

test("a split keeps its parts through the form and leaves out empty ones", () => {
  const saved = { categoryId: 4, shares: [{ memberId: null, amount: 55_000 }, { memberId: 2, amount: 55_000 }] };
  assert.deepEqual(parseSplit(splitForm(saved), 1, 110_000), saved);
  assert.deepEqual(parseSplit({ mine: "", others: { 2: " ", 1: "50" }, categoryId: "4" }, 1, 110_000), { categoryId: null, shares: [] });
  assert.deepEqual(parseSplit(emptySplit(), 1, 100), { categoryId: null, shares: [] });
});

test("a split cannot exceed the amount or hold something that is not money", () => {
  assert.throws(() => parseSplit({ mine: "600", others: { 2: "600" }, categoryId: "" }, 1, 110_000), /más que el importe/);
  assert.throws(() => parseSplit({ mine: "abc", others: {}, categoryId: "" }, 1, 110_000), /importes válidos/);
  assert.throws(() => parseSplit({ mine: "-5", others: {}, categoryId: "" }, 1, 110_000), /importes válidos/);
});
