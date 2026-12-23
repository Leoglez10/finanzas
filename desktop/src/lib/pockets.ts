// Pure rules of Apartados: where the money in a cajita came from.
import type { EntryRow } from "./api";

export const sourceOf = (row: Pick<EntryRow, "transferAccount" | "notes">) => row.transferAccount ?? (row.notes || "Registro directo");

/** Net of what each source put in and got back; only the ones that still have money there. Largest first. */
export function origins(rows: Pick<EntryRow, "transferAccount" | "notes" | "amount">[]): [string, number][] {
  const net = new Map<string, number>();
  for (const row of rows) net.set(sourceOf(row), (net.get(sourceOf(row)) ?? 0) + row.amount);
  return [...net].filter(([, amount]) => amount > 0).sort((a, b) => b[1] - a[1]);
}
