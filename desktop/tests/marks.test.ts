import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { brandOf, BRANDS, logoOf, markOf, SHOPS } from "../src/lib/marks.ts";

const icon = (name: string | null, category?: string, amount = -1) => markOf({ name, category, amount }).icon;

test("a known shop shows its own mark, whatever the merchant is called", () => {
  assert.equal(markOf({ name: "Philips", category: "Cuidado personal", shop: "amazon" }).icon, "amazon");
  assert.equal(markOf({ name: "Netflix", shop: "mercadolibre" }).icon, "handshake");
  assert.equal(markOf({ name: "Ulanimx", shop: "online" }).icon, "package");
  assert.equal(markOf({ name: "Zapatería", shop: "physical" }).icon, "store");
  assert.equal(markOf({ name: "Amazon", shop: "physical" }).icon, "store", "a shop chosen by hand wins over a shop in the name");
  assert.equal(markOf({ name: "Walmart", shop: "physical" }).icon, "walmart", "a brand says more than 'in person'");
});

test("brands, then the name, then the category", () => {
  assert.equal(icon("McDonald's Plaza Patria", "Antojos y salidas"), "mcdonalds");
  assert.equal(icon("HBO Max"), "hbo");
  assert.equal(icon("Uber Eats"), "ubereats");
  assert.equal(icon("Uber"), "uber");
  assert.equal(icon("Merpago*Ulanimx"), "handshake");
  assert.equal(icon("App Tickets"), "ticket");
  assert.equal(icon("GTA VI", "Tecnologia"), "gamepad");
  assert.equal(icon("Agua de caña", "Antojos y salidas"), "fork");
  assert.equal(icon("Fresh Salads Patria Go", "Comida"), "fork");
  assert.equal(icon("Minisuper Ctm", "Comida"), "store");
  assert.equal(icon("Xignis", "Trabajo", 1), "briefcase");
  assert.equal(icon("Ulises", "Cuidado personal"), "scissors");
});

test("a logo offered in a form fills in a name that shows that same logo", () => {
  for (const b of BRANDS) assert.equal(brandOf(b.label)?.label, b.label);
  assert.ok(BRANDS.filter(b => b.sub).length >= 30 && BRANDS.filter(b => b.shop).length >= 20);
  assert.equal(icon("Apple Music"), "applemusic");
  assert.equal(icon("YouTube Music"), "youtubemusic");
  assert.equal(brandOf(null), undefined);
});

test("nothing known still gets an icon", () => {
  assert.equal(icon(null), "bag");
  assert.equal(icon("Bruno", undefined, 1), "cash");
  assert.equal(markOf({ name: "Algo", fallback: "repeat" }).icon, "repeat");
});

test("every mark exists in the sprite", () => {
  const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
  const sprite = read("../index.html"), source = read("../src/lib/marks.ts");
  const used = [...source.matchAll(/icon: "(\w+)"|\/, "(\w+)"\]/g)].map(m => m[1] ?? m[2]).concat(BRANDS.map(b => b.mark.icon));
  assert.ok(used.length > 40, String(used.length));
  for (const name of [...used, ...Object.values(SHOPS).map(s => s.mark.icon), "bag", "cash"]) assert.ok(sprite.includes(`id="i-${name}"`), name);
});

test("the user's image is found by name, whatever its accents or capitals", () => {
  assert.equal(logoOf({ "hbo max": "data:x" }, markOf({ name: " HBO Máx " }).name), "data:x");
  assert.equal(logoOf({ "hbo max": "data:x" }, markOf({ name: null }).name), undefined);
});
