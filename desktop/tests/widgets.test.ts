import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { WIDE, WIDGETS } from "../src/lib/dashboard.ts";
import * as w from "../src/lib/widgets.ts";

const rust = readFileSync(new URL("../../crates/finanzas-core/src/service/widgets.rs", import.meta.url), "utf8");
/** The names of a `choice!` in Rust, in order. */
const names = (type: string) => [...rust.match(new RegExp(`\\b${type} \\{ (.*?) \\}\\);`, "s"))![1].matchAll(/= "([^"]+)"/g)].map(m => m[1]);
const data = { value: 0, previous: null, goal: null, start: "2026-12-01", end: "2026-12-31", rows: [], totalRows: 0, leftOut: 0 };
const row = { key: "7", label: "Oxxo", value: 1, previous: null, target: null, count: 1, date: null, detail: null, categoryId: null, accountId: null, entryId: null, shop: null };

test("the app offers exactly the choices the service knows", () => {
  for (const [type, options] of Object.entries({ WidgetSource: w.SOURCES, WidgetComponent: w.COMPONENTS, WidgetPeriod: w.PERIODS, WidgetKind: w.KINDS, WidgetGroup: w.GROUPS, WidgetMeasure: w.MEASURES, WidgetSort: w.SORTS, WidgetShow: w.SHOWS, WidgetGoalKind: w.GOAL_KINDS, WidgetColor: w.COLORS, WidgetBackground: w.BACKGROUNDS, WidgetLink: w.LINKS }))
    assert.deepEqual(Object.keys(options), names(type), type);
  assert.deepEqual([...rust.match(/WIDGET_ICONS: \[&str; \d+\] = \[(.*?)\]/s)![1].matchAll(/"([^"]+)"/g)].map(m => m[1]), w.ICONS);
  const page = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  for (const icon of [...w.ICONS, ...w.TEMPLATES.map(t => t.icon)]) assert.ok(page.includes(`id="i-${icon}"`), icon);
  const builtIn = [...rust.match(/BUILT_IN_WIDGETS: .*? = \[(.*?)\];/s)![1].matchAll(/\("([^"]+)", "([^"]+)", (true|false)\)/g)].map(m => [m[1], m[2], m[3] === "true"]);
  assert.deepEqual(WIDGETS.map(d => [d.id, d.title, !!d.hidden]), builtIn);
});

test("changing the source or the component always leaves something that can be drawn", () => {
  for (const source of Object.keys(w.SOURCES)) for (const component of Object.keys(w.COMPONENTS)) for (const group of Object.keys(w.GROUPS)) {
    const s = w.fit({ ...w.DEFAULTS, title: "x", source, component, group, measure: "count" });
    const at = `${source} ${component} ${group}`;
    assert.ok(w.componentsOf(source).includes(s.component) && w.groupsOf(source).includes(s.group), at);
    assert.equal(s.component === "text", source === "note", at);
    if (s.component === "line" && source === "movements") assert.ok(["day", "week", "month", "year"].includes(s.group), at);
    if (source !== "movements") assert.equal(s.measure, "sum", at);
    if (w.METERS.includes(s.component)) assert.ok(s.goal || ["budget", "wishes", "debts", "installments"].includes(source), at);
    assert.deepEqual(w.fit(s), s, `${at} is stable`);
  }
  for (const t of w.TEMPLATES) { const s = { ...w.DEFAULTS, ...t.spec }; assert.deepEqual(w.fit(s), s, t.name); }
});

test("sizes fit the grid whatever was asked", () => {
  for (const component of Object.keys(w.COMPONENTS)) for (const width of [null, 1, 6]) {
    const def = w.ownDef(4, { ...w.DEFAULTS, component, width, height: 1 });
    assert.ok(def.id === "w4" && def.size[0] >= def.min[0] && def.size[1] >= def.min[1]);
    for (const [cols, rows] of def.sizes) assert.ok(cols >= def.min[0] && cols <= WIDE && rows >= def.min[1]);
  }
});

test("a click opens the movements behind the number", () => {
  const s = { ...w.DEFAULTS, categories: [4], text: "uber" };
  assert.equal(w.routeOf(s, data), "movimientos?desde=2026-12-01&hasta=2026-12-31&tipo=gastos&categoria=4&q=uber");
  assert.equal(w.routeOf({ ...w.DEFAULTS, group: "payee" }, data, row), "movimientos?desde=2026-12-01&hasta=2026-12-31&tipo=gastos&q=Oxxo");
  assert.equal(w.routeOf({ ...w.DEFAULTS, group: "month", kind: "net" }, data, { ...row, key: "2026-11-01" }), "movimientos?desde=2026-11-01&hasta=2026-11-30");
  assert.equal(w.routeOf({ ...w.DEFAULTS, group: "account" }, data, { ...row, accountId: 2 }), "cuenta-2?desde=2026-12-01&hasta=2026-12-31&tipo=gastos");
  assert.equal(w.routeOf(w.DEFAULTS, data, { ...row, entryId: 9 }), "movimientos?ver=9");
  assert.equal(w.routeOf({ ...w.DEFAULTS, link: "none" }, data, row), null);
  assert.equal(w.routeOf({ ...w.DEFAULTS, link: "calendario" }, data), "calendario");
  assert.equal(w.routeOf({ ...w.DEFAULTS, source: "note", component: "text" }, data), null);
});

test("points in time read short on the axis and whole in the detail", () => {
  assert.deepEqual([w.labelOf({ group: "month", source: "movements" }, { key: "2026-12-01", label: "" }), w.labelOf({ group: "month", source: "movements" }, { key: "2026-12-01", label: "" }, true)], ["dic", "Diciembre 2026"]);
  assert.equal(w.labelOf({ group: "week", source: "movements" }, { key: "2026-12-07", label: "" }, true), "Semana del 7 dic");
  assert.equal(w.labelOf({ group: "weekday", source: "movements" }, { key: "3", label: "Miércoles" }), "Mié");
  assert.equal(w.periodText(w.DEFAULTS, data), "Diciembre 2026");
});

test("amounts, changes and goals say what they mean", () => {
  assert.deepEqual([w.amountOf(w.DEFAULTS, 123456), w.amountOf({ ...w.DEFAULTS, decimals: false }, 123456), w.amountOf({ ...w.DEFAULTS, measure: "count" }, 12)], ["$1,234.56", "$1,235", "12"]);
  assert.deepEqual([w.comparison({ ...data, value: 150, previous: 100 }), w.comparison({ ...data, value: 5, previous: 0 }), w.comparison(data)], ["+50.0% vs el periodo anterior", "Antes no había nada", ""]);
  const against = (goalKind: string, value: number) => { const { share, text, color } = w.standing({ ...w.DEFAULTS, goalKind }, value, 1000); return [share, text, color]; };
  assert.deepEqual(against("limit", 500), [50, "Quedan $5.00", "var(--brand)"]);
  assert.deepEqual(against("limit", 900), [90, "Quedan $1.00", "var(--warn)"]);
  assert.deepEqual(against("limit", 1200), [100, "Te pasaste $2.00", "var(--expense)"]);
  assert.deepEqual(against("target", 1200), [100, "Meta alcanzada", "var(--income)"]);
  assert.deepEqual(against("target", 400), [40, "Faltan $6.00", "var(--brand)"]);
});

test("a goal keeps its figure when switching between money and movements", () => {
  const money = { ...w.DEFAULTS, goal: 50000 }, count = { ...w.DEFAULTS, measure: "count", goal: 500 };
  assert.deepEqual([w.regoal(money, { ...money, measure: "count" }).goal, w.regoal(count, { ...count, measure: "sum" }).goal, w.regoal(money, { ...money, color: "blue" }).goal], [500, 50000, 50000]);
});

test("other figures, exact colors and changes per row", () => {
  // What each source can show is written twice; both have to say the same.
  const shows = rust.match(/fn shows\(self\).*?\n    \}/s)![0], id = (name: string) => rust.match(new RegExp(`\\b${name} = "([^"]+)"`))![1];
  for (const [, sources, list] of shows.matchAll(/(Self::[\w: |]+) => &\[(W::[^\]]+)\]/g)) for (const source of sources.split("|"))
    assert.deepEqual(w.showsOf(id(source.trim().slice(6))), ["auto", ...[...list.matchAll(/W::(\w+)/g)].map(m => id(m[1]))], source);
  assert.equal(w.fit({ ...w.DEFAULTS, source: "wishes", show: "minimum", component: "ring" }).show, "auto");
  assert.ok(w.fit({ ...w.DEFAULTS, source: "wishes", show: "left", component: "ring" }).goal);
  assert.equal(w.periodText({ ...w.DEFAULTS, source: "debts", show: "available" }, data), "Disponible");
  assert.equal(w.periodText({ ...w.DEFAULTS, caption: "para comida" }, data), "para comida");
  assert.ok(w.tokenOf("#820AD1").includes("#820AD1"));
  assert.deepEqual([[300, 100], [100, 300], [5, 5], [5, null]].map(([value, previous]) => w.moved(w.DEFAULTS, { value: value!, previous })), ["+$2.00", "−$2.00", "Igual", ""]);
});
