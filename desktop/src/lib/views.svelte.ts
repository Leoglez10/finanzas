// The layout chosen for each tab. Saved per profile on this computer, like the Resumen widgets.
import { app } from "./app.svelte";
import { defaultPref, readPrefs, tabOf, type Pref, type Prefs } from "./views";

const loaded = $state<Record<string, Prefs>>({});
const storeKey = () => `finanzas.views.${app.profiles.active}`;
const all = () => loaded[storeKey()] ?? readPrefs(localStorage.getItem(storeKey()));

export const currentTab = () => tabOf(app.route);
/** The current tab's layout; null on screens without views. */
export const currentPref = (): Pref | null => { const tab = currentTab(); return tab ? all()[tab] : null; };
export const viewIs = (id: string) => currentPref()?.view === id;
/** For `hidden={off("totales")}` on a section the user can turn off. */
export const off = (section: string) => currentPref()?.hidden.includes(section) ?? false;

export function setPref(patch: Partial<Pref>) {
  const tab = currentTab();
  if (!tab) return;
  const next = { ...all(), [tab]: { ...all()[tab], ...patch } };
  loaded[storeKey()] = next;
  localStorage.setItem(storeKey(), JSON.stringify(next));
}
export const resetPref = () => setPref(defaultPref(currentTab()));
