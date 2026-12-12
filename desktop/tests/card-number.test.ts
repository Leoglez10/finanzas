import test from "node:test";
import assert from "node:assert/strict";
import { cardLabel, parseLastFour } from "../src/lib/card-number.ts";

test("the optional card suffix preserves leading zeros and never truncates a longer number", () => {
  assert.equal(parseLastFour(""), null);
  assert.equal(parseLastFour("0042"), "0042");
  for (const invalid of ["42", "00421", "1a23", "００４２", "1234567812345678"]) {
    assert.throws(() => parseLastFour(invalid));
    assert.equal(cardLabel("Visa", invalid), "Visa");
  }
  assert.equal(cardLabel("Visa", "0042"), "Visa · •••• 0042");
  assert.equal(cardLabel("Visa", null), "Visa");
  assert.equal(cardLabel("Visa"), "Visa");
});
