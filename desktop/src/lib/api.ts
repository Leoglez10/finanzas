// Typed wrappers over the Rust commands in src-tauri. Money is always integer cents.
import { invoke } from "@tauri-apps/api/core";
import type { Kind, Plan } from "./goals";
import type { Shop } from "./marks";

export interface AccountOverview { lastFour?: string | null; id: number; name: string; offBudget: boolean; closed: boolean; sortOrder: number; balance: number; icon: string | null; color: string | null; image: string | null; pocketOf: number | null }
export interface EntryRow { id: number; date: string; amount: number; notes: string; cleared: boolean; accountId: number | null; categoryId: number | null; payeeId: number | null; accountName: string | null; payeeName: string | null; categoryName: string | null; wishId: number | null; wishItemId: number | null; transferCategoryId: number | null; transferAccountId: number | null; transferAccount: string | null; product: string; shop: Shop | null; shownShop: Shop | null }
export interface EntryInput { date: string; amount: number; accountId: number; payee: string; categoryId: number | null; notes: string; product: string; shop: Shop | null }
export interface Category { id: number; name: string; hidden: boolean }
export interface CategoryGroup { id: number; name: string; isIncome: boolean; categories: Category[] }
export interface Progress { categoryId: number; name: string; spent: number; budgeted: number }
export interface MonthSummary { income: number; expenses: number; budgeted: number; savingsRate: number | null }
export interface Overview {
  /** Money on hand, without cajitas or debts. */
  totalBalance: number;
  /** Net money moved into cajitas in the span; negative when more was taken out. */
  setAside: number;
  openAccountCount: number; current: MonthSummary; previous: MonthSummary;
  incomeChange: number | null; expensesChange: number | null; chart: { month: number; income: number; expenses: number }[];
  spendingTotal: number; spending: Progress[]; recentEntries: EntryRow[]; budgetSpent: number; budgetAssigned: number; budgetProgress: Progress[];
  firstRun: { hasAccount: boolean; hasCategorizedIncome: boolean; hasBudget: boolean };
}
export interface EntriesResult { rows: EntryRow[]; total: number; sum: number }
/** What someone else pays of something of mine. */
export interface Help { memberId: number; name: string; amount: number }
export type HelpFor = { kind: "schedule" | "wish" | "account"; id: number };
export interface UpcomingItem { scheduleId: number; name: string; date: string; amount: number; /** My part, signed like `amount`. */ mine: number; help: Help | null; accountId: number | null; account: string | null; autoPost: boolean; overdue: boolean; projectedBalance: number | null; familyMemberId?: number }
export interface Wish { id: number; name: string; price: number; url: string; notes: string; categoryId: number | null; reserved: number; archived: boolean; kind: Kind; targetDate: string | null; paid: number; achievedDate: string | null; help: Help | null }
export interface WishEvaluation { status: string; availableForWish: number | null; budgetShortfall: number | null; reservationDeficit: number; cashBalance: number | null; upcomingOutflows: number; cashShortfall: number | null; reasons: string[] }
export interface WishItem { id: number; wishId: number; name: string; amount: number; paid: boolean }
export interface WishItemDraft { id: number | null; name: string; amount: number; paid: boolean }
export interface WishContribution { wishId: number; date: string; amount: number }
export interface WishSpending { total: number; other: number; items: { itemId: number; spent: number }[] }
export interface WishView { wish: Wish; evaluation: WishEvaluation; plan: Plan | null; items: WishItem[]; contributions: WishContribution[]; spending: WishSpending }
export interface WishDraft { name: string; price: number; url: string; notes: string; categoryId: number | null; kind: Kind; targetDate: string | null; items: WishItemDraft[] | null }
export interface BudgetCategory { id: number; name: string; hidden: boolean; budgeted: number; activity: number; available: number; spentShare: number; /** Bought with cards off the budget; not in `activity`. */ onCard: number }
export interface BudgetView { month: number; toBudget: number; /** Money in the budget accounts: toBudget plus what every category has. */ cash: number; income: number; assigned: number; hint: string; uncategorizedIncome: number; groups: { id: number; name: string; isIncome: boolean; categories: BudgetCategory[] }[] }
export type SuggestedKind = "overspent" | "fixed" | "debt" | "usual" | "extra";
export interface SuggestedCategory { categoryId: number; name: string; before: number; after: number; parts: { kind: SuggestedKind; amount: number; text: string }[] }
export interface SomeoneElse { name: string; who: string; amount: number }
/** This month proposed from debts, payments due and habits. `free` is what is left once `pending` is set aside. */
export interface BudgetSuggestion { month: number; categories: SuggestedCategory[]; unplaced: { name: string; amount: number; text: string }[]; pending: number; free: number; short: number; covered: SomeoneElse[]; receivable: SomeoneElse[]; debtCategory: number | null; historyMonths: number }
export type Frequency = "daily" | "weekly" | "monthly" | "yearly";
export interface Recurrence { start: string; frequency: Frequency; interval: number; skipWeekend: boolean; weekendMode: string; endDate: string | null }
export interface Schedule { id: number; name: string; amount: number; autoPost: boolean; completed: boolean; nextDate: string | null; recurrence: Recurrence | null; accountId: number | null; categoryId: number | null; payeeId: number | null }
export interface ScheduleView { schedule: Schedule; nextDate: string | null; label: string; payee: string | null; account: string | null; help: Help | null }
export interface FamilyMember { id: number; name: string }
export interface FamilyCard { lastFour?: string | null; id: number; memberId: number; alias: string; cash: boolean }
/** Part of an expense a family member pays; without a member it is yours. */
export interface FamilyShare { memberId: number | null; amount: number }
export interface FamilySplit { categoryId: number | null; shares: FamilyShare[] }
export interface FamilyCovered { name: string; payer: string; amount: number; total: number; date: string | null; subscription: boolean }
export interface FamilyCharge { id: number; memberId: number; entryId: number | null; date: string; amount: number; name: string; product: string; paymentLabel: string; reimbursedDate: string | null; categoryId: number | null; shares: FamilyShare[] }
export interface FamilySubscription { id: number; name: string; amount: number; paymentLabel: string; frequency: Frequency | null; nextDate: string | null; autoPost: boolean; start: string | null; accountId: number | null; cardId: number | null; active: boolean; categoryId: number | null; shares: FamilyShare[] }
export interface FamilyDetails { cards: FamilyCard[]; charges: FamilyCharge[]; subscriptions: FamilySubscription[]; covered: FamilyCovered[] }
export interface FamilyDraft { name: string; amount: number; payment: import("./family").FamilyPayment; split?: FamilySplit }
export interface FamilySubscriptionDraft extends FamilyDraft { start: string; frequency: Frequency; autoPost: boolean }
export const familyMembers = () => invoke<FamilyMember[]>("family_members");
export const familyDetails = (memberId: number) => invoke<FamilyDetails>("family_details", { memberId });
export const addFamilyMember = (name: string) => invoke<FamilyMember>("add_family_member", { name });
export const renameFamilyMember = (id: number, name: string) => invoke<void>("rename_family_member", { id, name });
export const deleteFamilyMember = (id: number) => invoke<void>("delete_family_member", { id });
export const updateFamilyCharge = (memberId: number, id: number, edit: { date: string; name: string; amount: number; split?: FamilySplit }) => invoke<void>("update_family_charge", { memberId, id, edit });
export const deleteFamilyCharge = (memberId: number, id: number) => invoke<void>("delete_family_charge", { memberId, id });
export const setFamilyReimbursed = (memberId: number, id: number, paid: { date: string; accountId: number | null } | null) => invoke<void>("set_family_reimbursed", { memberId, id, paid });
export const addFamilyCard = (memberId: number, alias: string, lastFour: string | null = null) => invoke<FamilyCard>("add_family_card", { memberId, alias, lastFour });
export const addFamilyCash = (memberId: number, alias: string) => invoke<FamilyCard>("add_family_cash", { memberId, alias });
export const updateFamilyCard = (memberId: number, id: number, alias: string, lastFour: string | null) => invoke<FamilyCard>("update_family_card", { memberId, id, alias, lastFour });
export const deleteFamilyCard = (memberId: number, id: number) => invoke<void>("delete_family_card", { memberId, id });
export const addFamilyCharge = (memberId: number, draft: FamilyDraft & { date: string }) => invoke<FamilyCharge>("add_family_charge", { memberId, draft });
export const addFamilySubscription = (memberId: number, draft: FamilySubscriptionDraft) => invoke<number>("add_family_subscription", { memberId, draft });
export const updateFamilySubscription = (memberId: number, id: number, draft: FamilySubscriptionDraft) => invoke<void>("update_family_subscription", { memberId, id, draft });
export const deleteFamilySubscription = (memberId: number, id: number) => invoke<void>("delete_family_subscription", { memberId, id });
export const postFamilySubscription = (memberId: number, id: number) => invoke<Posted>("post_family_subscription", { memberId, id });
export const stopFamilySubscription = (memberId: number, id: number) => invoke<void>("stop_family_subscription", { memberId, id });
export interface ScheduleDraft { name: string; amount: number; accountId: number | null; categoryId: number | null; payee: string; frequency: Frequency; interval: number; start: string; skipWeekend: boolean; autoPost: boolean; once: boolean }
export interface Settings { enabled: boolean; days: number; hour: number; hidden_profiles: string[]; dark: boolean | null; palette: string; tray: boolean; autostart: boolean; auto_update: boolean; profile: string; profile_colors: Record<string, string>; debts_page: boolean; agents_write: boolean; agents_delete: boolean; agents_manage: boolean }
export interface ProfileView { slug: string; label: string; hidden: boolean; color: string | null }
export interface Profiles { active: string; list: ProfileView[] }
/** Every field optional; rates in basis points (4550 = 45.5%). */
export interface CardTerms { lastFour?: string | null; creditLimit: number | null; cutDay: number | null; dueDay: number | null; annualRate: number | null; minPayment: number | null }
export interface Installment { id: number; accountId: number; name: string; total: number; months: number; startDate: string; annualRate: number }
export type InstallmentDraft = Omit<Installment, "id">;
export interface InstallmentView { installment: Installment; monthly: number; billed: number; left: number; remaining: number }
export interface DebtView {
  accountId: number; name: string; isCard: boolean; terms: CardTerms | null; debt: number; help: Help | null; mine: number; available: number | null; utilization: number | null;
  lastCut: string | null; nextCut: string | null; dueDate: string | null; overdue: boolean;
  statement: number | null; toAvoidInterest: number | null; minimum: number | null; interestIfMinimum: number | null;
  installments: InstallmentView[]; missing: string[];
}
export interface DebtsView { total: number; mine: number; monthlyInstallments: number; debts: DebtView[] }
export interface ImportSummary { accounts: number; categories: number; payees: number; entries: number; schedules: number }

export const startupError = () => invoke<string | null>("startup_error");
export const accountsOverview = () => invoke<AccountOverview[]>("accounts_overview");
export const dataVersion = () => invoke<string>("data_version");
/** `span` months ending at `month` are added up; `previous` is the same number of months before them. */
export const overview = (month: number, chartMonths: number, span = 1) => invoke<Overview>("overview", { month, chartMonths, span });
export const entries = (filter: { accountId?: number; search?: string; limit?: number }) => invoke<EntriesResult>("entries", { filter });
export const addEntry = (entry: EntryInput) => invoke<EntryRow>("add_entry", { entry });
export const updateEntry = (id: number, entry: EntryInput) => invoke<EntryRow>("update_entry", { id, entry });
export const deleteEntry = (id: number) => invoke<EntryRow>("delete_entry", { id });
export const payeeSuggestions = (prefix: string) => invoke<string[]>("payee_suggestions", { prefix });
export const suggestedCategory = (payeeName: string) => invoke<number | null>("suggested_category", { payeeName });
/** The input that recreates a row exactly: used to undo deletes and edits. */
export const inputOf = (r: EntryRow): EntryInput => ({ date: r.date, amount: r.amount, accountId: r.accountId ?? 0, payee: r.payeeName ?? "", categoryId: r.categoryId, notes: r.notes, product: r.product, shop: r.shop });
export const categoriesGrouped = () => invoke<CategoryGroup[]>("categories_grouped");
/** Returns the id of the new category. */
export const createCategory = (groupId: number, name: string) => invoke<number>("create_category", { groupId, name });
export const createGroup = (name: string) => invoke<void>("change_group", { id: null, name });
/** Renames and/or hides a category; `null` keeps that field. Its movements stay. */
export const changeCategory = (id: number, name: string | null, hidden: boolean | null) => invoke<void>("change_category", { id, name, hidden });
export const renameGroup = (id: number, name: string) => invoke<void>("change_group", { id, name });
export const budget = (month: number) => invoke<BudgetView>("budget", { month });
export const suggestBudget = () => invoke<BudgetSuggestion>("suggest_budget");
/** Accepts "800", "+100", "-50" or arithmetic like "550*2"; returns the new cents or null when the text is invalid. */
export const assignBudget = (month: number, categoryId: number, text: string) => invoke<number | null>("assign_budget", { month, categoryId, text });
export const upcoming = () => invoke<UpcomingItem[]>("upcoming");
export const schedules = () => invoke<ScheduleView[]>("schedules");
export const saveSchedule = (id: number | null, draft: ScheduleDraft) => invoke<number>("save_schedule", { id, draft });
/** How a payment was really made; omitted fields come from the schedule. `cardId` is a family member's card or cash. */
export interface Paid { occurrence?: string; amount?: number; date?: string; accountId?: number | null; cardId?: number | null }
export interface Posted { entry: EntryRow | null; charge: FamilyCharge | null; memberId: number | null; before: Schedule }
export const postSchedule = (id: number, paid: Paid = {}) => invoke<Posted>("post_schedule", { id, paid });
/** Manual payments to ask about: from the reminder day until they are paid. */
export const pendingPayments = (force = false) => invoke<UpcomingItem[]>("pending_payments", { force });
export const skipSchedule = (id: number) => invoke<Schedule>("skip_schedule", { id });
export const deleteSchedule = (id: number) => invoke<Schedule>("delete_schedule", { id });
export const restoreSchedule = (schedule: Schedule) => invoke<number>("restore_schedule", { schedule });
/** CSV arrives as `text`; spreadsheets arrive as `sheets`, each already split into rows. */
export interface CsvFile { name: string; text: string; sheets: { name: string; rows: string[][] }[] | null }
export const readCsv = (path: string) => invoke<CsvFile>("read_csv", { path });
export const pickCsv = () => invoke<CsvFile | null>("pick_csv");
/** All rows or none; returns the new ids so the import can be undone. */
export const importEntries = (entries: EntryInput[]) => invoke<number[]>("import_entries", { entries });
/** Returns the new account id; a non-zero `opening` becomes a "Saldo inicial" movement dated `date`. */
export const saveTransfer = (id: number | null, t: { from: number; to: number; amount: number; date: string; notes: string; categoryId: number | null }) => invoke<EntryRow>("save_transfer", { id, ...t });
export const createAccount = (name: string, offBudget: boolean, opening: number | null, date: string, card: CardTerms | null = null) => invoke<number>("create_account", { name, offBudget, opening, date, card });
export const createPocket = (parentId: number, name: string) => invoke<number>("create_pocket", { parentId, name });
export const removePocket = (id: number) => invoke<void>("remove_pocket", { id });
/** `null` puts the icon or color back to the default; the image is kept. */
export const setAccountStyle = (accountId: number, icon: string | null, color: string | null) => invoke<void>("set_account_style", { accountId, icon, color });
/** Opens a file picker; false when the user cancels. */
export const pickAccountImage = (accountId: number) => invoke<boolean>("pick_account_image", { accountId });
export const clearAccountImage = (accountId: number) => invoke<void>("clear_account_image", { accountId });
export interface AccountEdit { name?: string; kind?: import("./accounts").AccountType; offBudget?: boolean; closed?: boolean }
export const editAccount = (id: number, edit: AccountEdit) => invoke<void>("edit_account", { id, edit });
export const deleteAccount = (id: number) => invoke<void>("delete_account", { id });
export interface LoanTerms { principal: number; annualRate: number; monthlyPayment: number; termMonths: number | null; startDate: string }
export interface Loan { accountId: number; name: string; terms: LoanTerms; owed: number; paid: number; payoff: { months: number; interest: number; endDate: string } | null }
export interface Investment { accountId: number; name: string; contributed: number; value: number; gain: number; history: { date: string; value: number }[] }
export interface Assets { loans: Loan[]; investments: Investment[] }
export const assets = (extra = 0) => invoke<Assets>("assets", { extra });
export const setLoan = (id: number, terms: LoanTerms | null) => invoke<void>("set_loan", { id, terms });
export const setInvestmentValue = (id: number, date: string, value: number | null) => invoke<void>("set_investment_value", { id, date, value });
export interface Subscription { scheduleId: number; name: string; amount: number; monthly: number; yearly: number; nextDate: string | null; account: string | null; previous: number | null; member: string | null; memberId: number | null; mine: boolean; covered: number; coveredMonthly: number }
export interface Report {
  months: { month: string; income: number; spending: number; netWorth: number; covered: number }[];
  days: { date: string; netWorth: number }[];
  categories: { name: string; current: number; previous: number; covered: number; previousCovered: number }[];
  payees: { name: string; amount: number; count: number }[];
  coveredBy: { name: string; amount: number }[];
}
export interface CalendarEvent { date: string; kind: "cut" | "payment" | "charge" | "income" | "posted" | "family"; name: string; amount: number | null; payer: string | null; estimated: boolean }
export const subscriptions = () => invoke<Subscription[]>("subscriptions");
export const report = (date: string) => invoke<Report>("report", { date });
export const monthCalendar = (date: string) => invoke<CalendarEvent[]>("month_calendar", { date });
export const exportCsv = () => invoke<boolean>("export_csv");
export const debts = () => invoke<DebtsView>("debts");
export const setHelp = (of: HelpFor, help: { memberId: number; amount: number } | null) => invoke<void>("set_help", { of, memberId: help?.memberId ?? null, amount: help?.amount ?? null });
/** `terms: null` stops treating the account as a credit card. */
export const setCardTerms = (accountId: number, terms: CardTerms | null) => invoke<void>("set_card_terms", { accountId, terms });
/** Per account id: last four digits of its debit card, or "hidden". */
export const debitCards = () => invoke<Record<number, string>>("debit_cards");
export const setDebitCard = (accountId: number, value: string | null) => invoke<void>("set_debit_card", { accountId, value });
export const saveInstallment = (id: number | null, draft: InstallmentDraft) => invoke<Installment>("save_installment", { id, draft });
/** Returns the removed plan, for undo. */
export const deleteInstallment = (id: number) => invoke<Installment>("delete_installment", { id });
/** `trust` is what to paste so the client stops asking on every call, when `config` does not cover it. */
export interface AgentView { name: string; connected: boolean; instructions: string; config: string; trust: [string, string] | null; skill: "missing" | "outdated" | "installed" }
/** Images the user gave to merchants and subscriptions, by name. */
export const logos = () => invoke<Record<string, string>>("logos");
/** Without a link it opens the file picker; false when they cancel. */
export const setLogo = (name: string, url: string | null) => invoke<boolean>("set_logo", { name, url });
export const clearLogo = (name: string) => invoke<void>("clear_logo", { name });
export const agents = () => invoke<AgentView[]>("agents");
/** Copies the skill to every agent. */
export const installSkill = () => invoke<void>("install_skill");
export const databasePath = () => invoke<string>("database_path");
export const refreshTray = () => invoke<void>("refresh_tray");
export const wishes = (archived = false) => invoke<WishView[]>("wishes", { archived });
export const saveWish = (id: number | null, draft: WishDraft) => invoke<Wish>("save_wish", { id, draft });
/** `amount` is the new total set aside (0 releases it), not a delta. */
export const reserveWish = (id: number, amount: number) => invoke<Wish>("reserve_wish", { id, amount });
/** Marks a line item paid or not; money set aside beyond what is still unpaid is released. */
export const setWishItemPaid = (id: number, paid: boolean) => invoke<Wish>("set_wish_item_paid", { id, paid });
/** Records the goal's expense(s) on the account and archives it as an achievement; returns the new movements for undo. */
export const completeWish = (id: number, accountId: number) => invoke<{ wish: Wish; entries: EntryRow[] }>("complete_wish", { id, accountId });
/** Tags a movement with a goal and optional line item; `wishId: null` removes the tag. */
export const tagEntry = (id: number, wishId: number | null, itemId: number | null) => invoke<EntryRow>("tag_entry", { id, wishId, itemId });
export const archiveWish = (id: number) => invoke<Wish>("archive_wish", { id });
export const restoreWish = (wish: Wish) => invoke<void>("restore_wish", { wish });
export const today = () => invoke<string>("today");
export const getSettings = () => invoke<Settings>("get_settings");
export const updateSettings = (patch: Partial<Settings>) => invoke<Settings>("update_settings", { patch });
export const profiles = () => invoke<Profiles>("profiles");
export const switchProfile = (slug: string) => invoke<void>("switch_profile", { slug });
export const createProfile = (name: string) => invoke<string>("create_profile", { name });
export const renameProfile = (from: string, name: string) => invoke<string>("rename_profile", { from, name });
export const deleteProfile = (slug: string) => invoke<void>("delete_profile", { slug });
export const testNotification = () => invoke<void>("test_notification");
/** [store is empty, the old macOS app's data exists] */
export const importAvailability = () => invoke<[boolean, boolean]>("import_availability");
export const importData = (source: "actual" | "legacy") => invoke<ImportSummary | null>("import_data", { source });

// finanzas-core reports wish rules in English; show them in Spanish.
const MESSAGES: Record<string, string> = {
  "Not enough unreserved category funds": "No hay suficiente dinero libre en esa categoría del presupuesto.",
  "Choose an expense category before reserving": "Elige una categoría de gasto antes de apartar dinero.",
  "Reservation must be between zero and the wish price": "Lo apartado debe estar entre cero y el precio.",
  "Release reserved funds before reducing the price": "Libera lo apartado antes de bajar el precio.",
  "Wish link must use http:// or https://": "El enlace debe empezar con http:// o https://",
  "Wish name must not be empty": "Ponle un nombre.",
  "Wish price must be greater than zero": "El precio debe ser mayor a cero.",
  "Archived wishes cannot be edited": "Un deseo archivado no se puede editar.",
  "Income categories cannot be budgeted": "Elige una categoría de gasto, no de ingreso.",
};
export const errorText = (e: unknown) => MESSAGES[String(e)] ?? String(e);
/** Something an agent just did; `route` is the screen where it is, `amount` in currency units. */
export interface AgentChange { at: number; text: string; amount: number | null; route: string }
/** `idle`: milliseconds since its last call. */
export interface AgentActivity { agent: string | null; idle: number; changes: AgentChange[] }
export const agentActivity = () => invoke<AgentActivity[]>("agent_activity");

/** What a widget reads and how it looks; the same definition an agent writes (see service/widgets.rs). */
export interface WidgetSpec {
  title: string; source: string; component: string;
  period: string; start: string | null; end: string | null; days: number;
  kind: string; categories: number[]; accounts: number[]; text: string; shop: Shop | null; min: number | null; max: number | null; includeOffBudget: boolean;
  /** Several texts go separated by commas. */ exceptCategories: number[]; exceptAccounts: number[]; exceptText: string; /** 1 is Monday. */ weekdays: number[];
  show: string; running: boolean; group: string; measure: string; sort: string; limit: number | null; compare: boolean; goal: number | null; goalKind: string;
  note: string; icon: string | null; color: string; /** #rrggbb instead of `color`. */ tint: string | null; caption: string; center: boolean; showLogo: boolean; background: string; showTitle: boolean; showTotal: boolean; showIcons: boolean; showShare: boolean; decimals: boolean; dense: boolean;
  link: string; width: number | null; height: number | null;
}
export interface WidgetRow { key: string; label: string; value: number; previous: number | null; target: number | null; count: number; date: string | null; detail: string | null; categoryId: number | null; accountId: number | null; entryId: number | null; shop: Shop | null }
/** Cents, except when the widget counts movements. */
export interface WidgetData { value: number; previous: number | null; goal: number | null; start: string | null; end: string | null; rows: WidgetRow[]; totalRows: number; leftOut: number }
export interface WidgetView { id: number; spec: WidgetSpec; data: WidgetData | null; error: string | null }
export interface Dashboard { layout: string | null; widgets: WidgetView[]; profile: string }
export const dashboard = (start: string, end: string) => invoke<Dashboard>("dashboard", { start, end });
export const saveDashboardLayout = (layout: string, profile: string) => invoke<boolean>("save_dashboard_layout", { layout, profile });
export const previewWidget = (spec: WidgetSpec, start: string, end: string) => invoke<WidgetData>("preview_widget", { spec, start, end });
export const saveWidget = (id: number | null, spec: WidgetSpec, restore = false) => invoke<number>("save_widget", { id, spec, restore });
export const deleteWidget = (id: number) => invoke<void>("delete_widget", { id });
