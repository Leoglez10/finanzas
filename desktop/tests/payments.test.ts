// Run: npm --prefix desktop test
import { test } from "node:test";
import assert from "node:assert/strict";
import { paidWith, paymentKey, SNOOZE_MS, toAsk } from "../src/lib/payments.ts";

const bus = { scheduleId: 1, date: "2026-12-31" }, ticket = { scheduleId: 2, date: "2027-01-05" };

test("“Todavía no” keeps quiet for a while and only for that date", () => {
  const snoozed = new Map([[paymentKey(bus), 1000 + SNOOZE_MS]]);
  assert.deepEqual(toAsk([bus, ticket], snoozed, 1000), [ticket]);
  assert.deepEqual(toAsk([bus, ticket], snoozed, 1000 + SNOOZE_MS), [bus, ticket]);
  assert.deepEqual(toAsk([{ ...bus, date: "2027-01-31" }], snoozed, 1000), [{ ...bus, date: "2027-01-31" }]);
  assert.deepEqual(toAsk([bus], snoozed, 1000, true), [bus]);
});

test("the answer says how much, when and whose money it was", () => {
  const form = { amount: "1,802.50", date: "2027-01-03", source: "personal:4" };
  assert.deepEqual(paidWith(ticket, form), { occurrence: "2027-01-05", amount: 180250, date: "2027-01-03", accountId: 4, cardId: null });
  assert.deepEqual(paidWith(ticket, { ...form, source: "external:2" }), { occurrence: "2027-01-05", amount: 180250, date: "2027-01-03", accountId: null, cardId: 2 });
  assert.throws(() => paidWith(ticket, { ...form, amount: "0" }), /monto mayor a cero/);
  assert.throws(() => paidWith(ticket, { ...form, source: "" }), /de dónde salió/);
});
