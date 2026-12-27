// What a relative pays of something of mine; the rest is my part. The core works out the parts.
import type { Help } from "./api";
import { money } from "./format.ts";

/** "Mamá paga $1,500.00 · a ti te tocan $1,234.50", or "Lo paga Mamá" when nothing is left for me. `mine` is positive. */
export const helpText = (help: Help, mine: number) => mine ? `${help.name} paga ${money(help.amount)} · a ti te tocan ${money(mine)}` : `Lo paga ${help.name}`;
/** My part of a positive amount. */
export const myPart = (total: number, help: Help | null | undefined) => Math.max(0, total - (help?.amount ?? 0));
