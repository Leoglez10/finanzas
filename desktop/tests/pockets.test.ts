// Run: npm --prefix desktop test
import { test } from "node:test";
import assert from "node:assert/strict";
import { origins } from "../src/lib/pockets.ts";

test("each source shows what it still has in the cajita", () => {
  const row = (transferAccount: string | null, amount: number, notes = "") => ({ transferAccount, amount, notes });
  assert.deepEqual(origins([row("BBVA", 90000), row("Nu", 100000), row("BBVA", -40000)]), [["Nu", 100000], ["BBVA", 50000]]);
  assert.deepEqual(origins([row("BBVA", 500), row("Cartera", -500), row(null, 200, "Saldo inicial")]), [["BBVA", 500], ["Saldo inicial", 200]]);
  assert.deepEqual(origins([]), []);
});
