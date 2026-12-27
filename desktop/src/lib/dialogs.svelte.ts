// Which dialog is open and with what. Dialog components watch this and call showModal().
import type { EntryRow, ScheduleView, Wish, WishItem } from "./api";
import type { Mark, Shop } from "./marks";

export type EntryKind = "gasto" | "ingreso" | "transferencia";
export interface EntryDraft { cents?: number | null; payee?: string; categoryId?: number | null; accountId?: number | null; toId?: number; date?: Date; product?: string; shop?: Shop | null }
export const entryDialog = $state({ open: false, kind: "gasto" as EntryKind, row: null as EntryRow | null, draft: null as EntryDraft | null });

export function openEntry(kind: EntryKind, row: EntryRow | null = null, draft: EntryDraft | null = null) {
  Object.assign(entryDialog, { open: true, kind, row, draft });
}

export const scheduleDialog = $state({ open: false, view: null as ScheduleView | null, subscription: false });
/** `subscription` asks only what a subscription needs and offers the known logos. */
export function openSchedule(view: ScheduleView | null = null, subscription = false) { Object.assign(scheduleDialog, { open: true, view, subscription }); }
export const wishDialog = $state({ open: false, wish: null as Wish | null, items: [] as WishItem[] });
export function openWish(wish: Wish | null = null, items: WishItem[] = []) { Object.assign(wishDialog, { open: true, wish, items }); }
import type { CsvFile } from "./api";
export const importDialog = $state({ open: false, file: null as CsvFile | null });
export function openImport(file: CsvFile) { Object.assign(importDialog, { open: true, file }); }
/** `id` 0 creates an account; otherwise it edits that one. `type` skips the type step. */
export const accountDialog = $state({ open: false, id: 0, type: null as import("./accounts").AccountType | null, created: null as ((id: number) => void) | null });
export function openAccount() { Object.assign(accountDialog, { open: true, id: 0, type: null }); }
export function openAccountEdit(id: number) { Object.assign(accountDialog, { open: true, id, type: null }); }
/** New account with the credit-card switch already on. */
export function openCardAccount() { Object.assign(accountDialog, { open: true, id: 0, type: "credit" }); }
/** New card from another form: `created` gets it and the app stays where it is. */
export function openNewCard(created: (id: number) => void) { Object.assign(accountDialog, { open: true, id: 0, type: "credit", created }); }
export function openTypedAccount(type: import("./accounts").AccountType) { Object.assign(accountDialog, { open: true, id: 0, type }); }
import type { DebtView, Installment } from "./api";
export const cardDialog = $state({ open: false, debt: null as DebtView | null, accountId: 0, lastFour: "" });
/** Without a debt it turns an existing account into a card; `accountId` preselects it. */
export function openCard(debt: DebtView | null = null, accountId = 0, lastFour = "") { Object.assign(cardDialog, { open: true, debt, accountId, lastFour }); }
export const installmentDialog = $state({ open: false, accountId: 0, plan: null as Installment | null });
export function openInstallment(accountId: number, plan: Installment | null = null) { Object.assign(installmentDialog, { open: true, accountId, plan }); }
export const accountStyleDialog = $state({ open: false, accountId: 0 });
export function openAccountStyle(accountId: number) { Object.assign(accountStyleDialog, { open: true, accountId }); }
/** One thing shown to be read, not edited. Empty facts are left out. */
export interface Detail {
  name: string; mark: Mark; cents: number; signed?: boolean;
  chip?: { text: string; tone?: "warn" | "bad" | "ok" } | null;
  facts: [string, string | false | null | undefined][];
  /** Every way out of it: the first ones are plain, `primary` stands out. */
  actions: { label: string; icon: string; primary?: boolean; run: () => unknown }[];
}
export const detailDialog = $state({ open: false, detail: null as Detail | null });
export function openDetail(detail: Detail) { Object.assign(detailDialog, { open: true, detail }); }
export const logoDialog = $state({ open: false, mark: null as Mark | null });
export function openLogo(mark: Mark) { Object.assign(logoDialog, { open: true, mark }); }
import type { WidgetSpec } from "./api";
/** `id` null makes a new widget. `start` and `end` are the days Resumen shows, for the preview. */
export const widgetDialog = $state({ open: false, id: null as number | null, spec: null as WidgetSpec | null, start: "", end: "" });
export function openWidget(id: number | null, spec: WidgetSpec | null, start: string, end: string) { Object.assign(widgetDialog, { open: true, id, spec, start, end }); }
import type { Help, HelpFor } from "./api";
/** `total` is what there is to pay, positive; `help` is who pays part of it now. */
export interface Helped { target: HelpFor; name: string; total: number; help: Help | null }
export const helpDialog = $state({ open: false, item: null as Helped | null });
export function openHelp(item: Helped) { Object.assign(helpDialog, { open: true, item }); }
