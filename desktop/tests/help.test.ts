import { test } from "node:test";
import assert from "node:assert/strict";
import { helpText, myPart } from "../src/lib/help.ts";
import { asksSource } from "../src/lib/payments.ts";

test("says who pays and what is left for me", () => {
  const mom = { memberId: 1, name: "Mamá", amount: 150000 };
  assert.equal(helpText(mom, myPart(273450, mom)), "Mamá paga $1,500.00 · a ti te tocan $1,234.50");
  assert.equal(helpText(mom, myPart(100000, mom)), "Lo paga Mamá");
  assert.equal(myPart(5000, null), 5000);
});
test("a payment asks where the money came from when nobody said it or someone else pays it", () => {
  assert.equal(asksSource({ accountId: 1, amount: -100, mine: -100 }), false);
  assert.equal(asksSource({ accountId: 1, amount: -100, mine: 0 }), true);
  assert.equal(asksSource({ accountId: null, amount: -100, mine: -100 }), true);
  assert.equal(asksSource({ accountId: 1, amount: 100, mine: 100 }), false);
});
