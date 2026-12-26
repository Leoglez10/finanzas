// Run: pnpm --dir desktop test
import { test } from "node:test";
import assert from "node:assert/strict";
import { MAX_ROWS, NARROW, WIDE, WIDGETS, merge, move, narrowed, readLayout, takeOver, reading, resize, settle, step, toggle, type Slot } from "../src/lib/dashboard.ts";

const shown = (slots: Slot[]) => slots.filter(s => !s.hidden);
const base = () => settle(reading(shown(readLayout(null).wide)));
const cell = (slots: Slot[], id: string) => { const s = slots.find(o => o.id === id)!; return [s.x, s.y, s.w, s.h]; };
const byId = (slots: Slot[]) => [...slots].sort((a, b) => a.id.localeCompare(b.id));
function sound(slots: Slot[], cols: number, what: string) {
  for (const a of slots) {
    assert.ok(a.x >= 0 && a.y >= 0 && a.x + a.w <= cols, `${what}: ${a.id} is inside the grid`);
    for (const b of slots) assert.ok(a === b || a.x >= b.x + b.w || b.x >= a.x + a.w || a.y >= b.y + b.h || b.y >= a.y + a.h, `${what}: ${a.id} overlaps ${b.id}`);
  }
}

test("nothing saved or broken JSON: the default arrangement", () => {
  for (const saved of [null, "{nope", "7", "null", "[null]"]) {
    const { wide, narrow } = readLayout(saved);
    assert.equal(wide.length, WIDGETS.length);
    assert.equal(narrow, null);
    sound(shown(wide), WIDE, "default");
  }
  assert.deepEqual([cell(base(), "hero"), cell(base(), "pagos"), cell(base(), "kpis")], [[0, 0, 4, 2], [4, 0, 2, 2], [0, 2, 6, 1]]);
});

test("a layout from 0.19 keeps its order, widths and hidden widgets", () => {
  const { wide } = readLayout(JSON.stringify([{ id: "chart", hidden: false, span: 2 }, { id: "gone", hidden: false }, { id: "hero", hidden: false, span: 4 }, { id: "kpis", hidden: true, span: 6 }]));
  assert.deepEqual([cell(wide, "chart"), cell(wide, "hero")], [[0, 0, 2, 3], [2, 0, 4, 2]]);
  assert.equal(wide.find(s => s.id === "kpis")!.hidden, true);
  assert.equal(wide.length, WIDGETS.length);
  sound(settle(reading(shown(wide))), WIDE, "migrated");
});

test("a saved layout round-trips; bad values are fixed", () => {
  const layout = { wide: merge(readLayout(null).wide, move(base(), "chart", 0, 0, WIDE)), narrow: null };
  assert.deepEqual(readLayout(JSON.stringify(layout)), layout);
  const { wide } = readLayout(JSON.stringify({ wide: [{ id: "hero", x: 5, y: -3, w: 99, h: 0 }] }));
  sound(settle(reading(shown(wide))), WIDE, "repaired");
});

test("every widget reaches every cell without overlaps, and going back undoes it", () => {
  for (const cols of [WIDE, NARROW]) {
    const start = cols === WIDE ? base() : settle(reading(shown(narrowed(readLayout(null).wide))));
    for (const s of start) {
      const columns = new Set<number>();
      for (let x = 0; x <= cols - s.w; x++) for (let y = 0; y <= 20; y++) {
        const next = move(start, s.id, x, y, cols);
        sound(next, cols, `${s.id} to ${x},${y}`);
        assert.equal(next.length, start.length);
        columns.add(cell(next, s.id)[0]);
      }
      assert.equal(columns.size, cols - s.w + 1, `${s.id} reaches every column`);
      assert.deepEqual(byId(move(start, s.id, s.x, s.y, cols)), byId(start), `${s.id} back in place`);
      assert.equal(cell(move(start, s.id, s.x, 0, cols), s.id)[1], 0, `${s.id} reaches the top`);
    }
  }
});

test("neighbors in a row trade places and nothing else moves", () => {
  const next = move(base(), "hero", 1, 0, WIDE);
  assert.deepEqual([cell(next, "hero"), cell(next, "pagos"), cell(next, "kpis")], [[2, 0, 4, 2], [0, 0, 2, 2], [0, 2, 6, 1]]);
  const back = move(next, "hero", 0, 0, WIDE);
  assert.deepEqual([cell(back, "hero"), cell(back, "pagos")], [[0, 0, 4, 2], [4, 0, 2, 2]]);
});

test("the arrow keys move past the widget in the way", () => {
  assert.deepEqual(cell(step(base(), "hero", 1, 0, WIDE), "hero"), [2, 0, 4, 2]);
  assert.deepEqual(cell(step(base(), "hero", 0, 1, WIDE), "kpis").slice(0, 2), [0, 2], "pagos still holds the strip");
  const start = base();
  assert.equal(step(start, "hero", 0, -1, WIDE), start, "already at the top");
});

test("resize stays between the minimum and the grid, and pushes others away", () => {
  for (const s of base()) for (let w = 0; w <= 8; w++) for (let h = 0; h <= 8; h++) {
    const next = resize(base(), s.id, w, h, WIDE), [, , nw, nh] = cell(next, s.id);
    sound(next, WIDE, `${s.id} ${w}x${h}`);
    const [minW, minH] = WIDGETS.find(d => d.id === s.id)!.min;
    assert.ok(nw >= minW && nw <= WIDE && nh >= minH && nh <= MAX_ROWS);
  }
  assert.deepEqual(cell(resize(base(), "pagos", 6, 2, WIDE), "pagos"), [0, 0, 6, 2], "moves left to fit");
});

test("hiding and showing again returns a widget to its place, in both widths", () => {
  const start = { wide: readLayout(null).wide, narrow: narrowed(readLayout(null).wide) };
  const off = toggle(start, "kpis");
  assert.ok(off.wide.find(s => s.id === "kpis")!.hidden && off.narrow!.find(s => s.id === "kpis")!.hidden);
  assert.deepEqual(toggle(off, "kpis"), start);
});

test("every size button gives a size the widget accepts", () => {
  for (const d of WIDGETS) for (const [w, h] of [...d.sizes, d.size]) assert.ok(w >= d.min[0] && w <= WIDE && h >= d.min[1] && h <= MAX_ROWS, d.id);
});

test("the narrow arrangement leaves no widget beside an empty half", () => {
  const slots = shown(narrowed(readLayout(null).wide));
  sound(slots, NARROW, "narrow");
  assert.deepEqual(cell(slots, "pagos"), [0, 2, 4, 2]);
});

test("an arrangement made by an agent is packed in its order, with the user's own widgets", () => {
  const own = [{ id: "w3", title: "Mío", size: [2, 2] as [number, number], sizes: [], min: [2, 1] as [number, number] }];
  const made = readLayout(JSON.stringify([{ id: "w3", hidden: false, w: 4, h: null }, { id: "pagos", hidden: false, w: 2, h: 2 }, { id: "hero", hidden: true, w: null, h: null }]), own);
  assert.deepEqual([cell(made.wide, "w3"), cell(made.wide, "pagos")], [[0, 0, 4, 2], [4, 0, 2, 2]]);
  assert.equal(made.wide.find(s => s.id === "hero")!.hidden, true);
  assert.deepEqual(readLayout(JSON.stringify(made), own), made, "saved by the app, it reads back the same");
  // One the arrangement does not know yet goes below, and one that was deleted leaves.
  const base = readLayout(null), added = readLayout(JSON.stringify(base), own);
  assert.equal(cell(added.wide, "w3")[1], Math.max(...base.wide.map(s => s.y + s.h)));
  assert.ok(!readLayout(JSON.stringify(made)).wide.some(s => s.id === "w3"));
  assert.deepEqual(cell(resize(made.wide, "w3", 1, 1, WIDE, own[0].min), "w3").slice(2), [2, 1]);
});

test("the 0.19 arrangement is taken over, with what an agent asked for meanwhile", () => {
  const old = JSON.stringify([{ id: "recientes", hidden: false, span: 6 }, { id: "deseos", hidden: false, span: 3 }, { id: "hero", hidden: true, span: 4 }]);
  assert.deepEqual(takeOver(old, null), readLayout(old));
  const agent = JSON.stringify({ list: [{ id: "deseos", hidden: false, w: 2, h: null, moved: true }, { id: "hero", hidden: false, w: null, h: null, moved: false }], narrow: null });
  const taken = takeOver(old, agent)!;
  assert.deepEqual([cell(taken.wide, "deseos"), cell(taken.wide, "recientes").slice(2)], [[0, 0, 2, 3], [6, 3]]);
  assert.equal(taken.wide.find(s => s.id === "hero")!.hidden, true, "what the agent did not touch stays as the user had it");
  assert.equal(takeOver(old, JSON.stringify(readLayout(null))), null, "one the app already saved wins");
});

test("an agent's change keeps the narrow arrangement, without overlaps", () => {
  const slot = (id: string, y: number, w = 4) => ({ id, hidden: false, x: 0, y, w, h: 2 });
  const kept = readLayout(JSON.stringify({ list: [{ id: "hero", hidden: false, w: null, h: null }], narrow: [slot("pagos", 0), slot("kpis", 1), slot("gasto", 6, 2)] })).narrow!;
  sound(kept.filter(s => !s.hidden), NARROW, "narrow after an agent");
  assert.deepEqual([cell(kept, "pagos")[1], cell(kept, "kpis")[1], cell(kept, "gasto")[2]], [0, 2, 2]);
});
