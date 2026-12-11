import test from "node:test";
import assert from "node:assert/strict";
import { familyPayment, familyMonthTotal, validateFamilyAlias } from "../src/lib/family.ts";

test("same numeric id remains distinct across personal and external payment menus", () => {
  assert.deepEqual(familyPayment("personal:2"), { kind: "personal", accountId: 2 });
  assert.deepEqual(familyPayment("external:2"), { kind: "external", cardId: 2 });
  assert.equal(familyPayment(""), null);
  assert.equal(familyPayment("external:0"), null);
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
  assert.throws(() => validateFamilyAlias("  ", []), /Escribe un alias/);
});
