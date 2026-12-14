import { accountKind } from "./cards.ts";
// Account look: preset icons and colors (same names finanzas-core accepts) and the default for each account.
export const ACCOUNT_ICONS: [string, string][] = [["bank", "Banco"], ["card", "Tarjeta"], ["cash", "Efectivo"], ["wallet", "Cartera"], ["piggy", "Ahorro"], ["chart", "Inversión"], ["house", "Casa"], ["car", "Auto"], ["gift", "Regalo"], ["shield", "Emergencias"], ["star", "Favorita"], ["plane", "Viajes"]];
export const ACCOUNT_COLORS: [string, string, string][] = [["violet", "Violeta", "#7C5CF5"], ["blue", "Azul", "#3B82F6"], ["teal", "Turquesa", "#14B8A6"], ["green", "Verde", "#22A06B"], ["lime", "Lima", "#84CC16"], ["yellow", "Amarillo", "#EAB308"], ["orange", "Naranja", "#F97316"], ["red", "Rojo", "#EF4444"], ["pink", "Rosa", "#EC4899"], ["gray", "Gris", "#64748B"]];

export interface AccountLook { offBudget: boolean; icon: string | null; color: string | null; image: string | null }
/** Accounts without a chosen icon keep the old look: a chart for off-budget, a card otherwise. */
export const accountIcon = (a: Pick<AccountLook, "offBudget" | "icon">) => a.icon ?? (a.offBudget ? "chart" : "card");
export const accountColor = (name: string | null) => ACCOUNT_COLORS.find(c => c[0] === name)?.[2] ?? null;

/** What a new account is. The type decides its icon, which is how the Tarjetas screen tells them apart. */
export const ACCOUNT_TYPES = [
  { id: "debit", label: "Débito", hint: "Cuenta con tarjeta", icon: "card", offBudget: false, placeholder: "BBVA nómina" },
  { id: "credit", label: "Crédito", hint: "Corte y pagos", icon: "card", offBudget: false, placeholder: "Nu crédito" },
  { id: "cash", label: "Efectivo", hint: "Tu cartera", icon: "wallet", offBudget: false, placeholder: "Cartera" },
  { id: "savings", label: "Ahorro", hint: "Dinero apartado", icon: "piggy", offBudget: false, placeholder: "Ahorro viaje" },
  { id: "investment", label: "Inversión", hint: "Fuera del presupuesto", icon: "chart", offBudget: true, placeholder: "CETES" },
  { id: "loan", label: "Préstamo", hint: "Algo que debes", icon: "house", offBudget: false, placeholder: "Crédito del auto" },
  { id: "other", label: "Otra", hint: "Elige el icono", icon: null, offBudget: false, placeholder: "Cuenta principal" },
] as const;
export type AccountType = typeof ACCOUNT_TYPES[number]["id"];

/** The type of an existing account; mirrors `account_types` in finanzas-core. */
export function accountType(account: { name: string; icon: string | null; offBudget: boolean }, isCredit: boolean, debit: string | undefined): AccountType {
  if (isCredit) return "credit";
  if (debit && debit !== "hidden") return "debit";
  if (account.icon === "piggy") return "savings";
  if (account.icon === "chart") return "investment";
  if (account.icon === "house" || account.icon === "car") return "loan";
  const kind = accountKind(account, false, undefined);
  return kind === "wallet" ? "cash" : kind === "debit" || kind === "credit-pending" ? "debit" : "other";
}
