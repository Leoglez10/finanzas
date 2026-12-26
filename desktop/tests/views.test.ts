import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { TABS, defaultPref, readPrefs, tabOf } from "../src/lib/views.ts";

test("every tab offers three different views whose icons exist", () => {
  const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  for (const [tab, def] of Object.entries(TABS)) {
    assert.equal(new Set(def.views.map(v => v.id)).size, 3, tab);
    for (const v of def.views) assert.ok(html.includes(`id="i-${v.icon}"`), `${tab}: ${v.icon}`);
  }
});

test("accounts share the Movimientos layout and other screens have none", () => {
  assert.equal(tabOf("cuenta-4?desde=2026-11-01"), "movimientos");
  assert.equal(tabOf("proximos"), "proximos");
  for (const route of ["resumen", "ajustes/perfil", "constructor", ""]) assert.equal(tabOf(route), "");
});

test("a saved layout is kept and anything damaged falls back to the original", () => {
  const good = { view: "cuadros", size: "l", compact: true, hidden: ["totales"] };
  assert.deepEqual(readPrefs(JSON.stringify({ proximos: good })).proximos, good);
  assert.deepEqual(readPrefs(JSON.stringify({ proximos: { view: "nope", size: 9, compact: "yes", hidden: ["nope"] } })).proximos, defaultPref("proximos"));
  for (const bad of [null, "{{", "null", "[]", '{"proximos":null}', '{"proximos":{"hidden":"totales"}}']) assert.deepEqual(readPrefs(bad).proximos, defaultPref("proximos"));
});
