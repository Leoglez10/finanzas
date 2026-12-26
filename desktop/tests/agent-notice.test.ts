import assert from "node:assert/strict";
import { test } from "node:test";
import { nothing, step } from "../src/lib/agent-notice.ts";

const change = (at: number) => ({ at, text: `Nuevo: ${at}`, amount: null, route: "movimientos" });
const claude = (idle: number, ...at: number[]) => [{ agent: "Claude", idle, changes: at.map(change) }];

test("it says who works, then what changed, newest first", () => {
  let n = step(nothing, claude(60_000, 1));
  assert.deepEqual([n.working, n.done.length], [null, 0], "changes from before opening are not news");
  n = step(n, claude(500, 1, 2));
  assert.deepEqual([n.working, n.done.length], ["Claude", 0], "nothing is announced while it works");
  n = step(n, claude(500, 1, 2, 3));
  n = step(n, claude(9000, 1, 2, 3));
  assert.deepEqual([n.working, n.who, n.done.map(c => c.at)], [null, "Claude", [3, 2]]);
  assert.deepEqual(step(n, claude(12_000, 1, 2, 3)).done.map(c => c.at), [3, 2], "announced once");
});

test("only reading leaves no notice, and an unknown client has a name too", () => {
  let n = step(nothing, []);
  n = step(n, [{ agent: null, idle: 0, changes: [] }]);
  assert.equal(n.working, "Un agente");
  assert.equal(step(n, [{ agent: null, idle: 9000, changes: [] }]).done.length, 0);
});
