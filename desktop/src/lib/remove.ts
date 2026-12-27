// Deleting from any screen or form goes through here, so every one of them can be undone the same way.
import * as api from "./api";
import { refresh } from "./app.svelte";
import { remember } from "./undo.svelte";

export async function removeSchedule(id: number) {
  const help = (await api.schedules()).find(v => v.schedule.id === id)?.help;
  const before = await api.deleteSchedule(id);
  remember(`Eliminaste “${before.name}”`, async () => {
    const back = await api.restoreSchedule(before);
    if (help) await api.setHelp({ kind: "schedule", id: back }, help);
    await refresh();
  });
  await refresh();
}

export async function removeInstallment(id: number) {
  const removed = await api.deleteInstallment(id);
  remember(`Quitaste “${removed.name}”`, () => api.saveInstallment(null, removed).then(refresh));
  await refresh();
}

export async function removeEntry(row: api.EntryRow) {
  const before = api.inputOf(row);
  await api.deleteEntry(row.id);
  // ponytail: undo re-adds the movement with a new id; a link to its scheduled payment is not restored.
  // A transfer comes back whole, both sides.
  const restore = row.transferAccountId
    ? () => api.saveTransfer(null, { from: row.amount < 0 ? row.accountId! : row.transferAccountId!, to: row.amount < 0 ? row.transferAccountId! : row.accountId!, amount: Math.abs(row.amount), date: row.date, notes: row.notes, categoryId: row.transferCategoryId })
    : () => api.addEntry(before).then(e => row.wishId || row.wishItemId ? api.tagEntry(e.id, row.wishId, row.wishItemId) : e);
  remember(`Eliminado: ${row.transferAccountId ? "transferencia" : row.payeeName ?? "movimiento"}`, () => restore().then(refresh));
  await refresh();
}
