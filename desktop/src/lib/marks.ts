// The icon beside a movement, a payment or a subscription: its shop, its brand, or what its name and category say it is.
import { norm } from "./quick-parse.ts";

export type Shop = "amazon" | "mercadolibre" | "online" | "physical";
/** `color` and `tile` (what is behind it) are the brand's; without them the icon is neutral; `name` finds the user's own image. */
export interface Mark { icon: string; color?: string; tile?: string; name?: string }
/** The image the user gave to that name, if any. */
export const logoOf = (logos: Record<string, string>, name?: string): string | undefined => name ? logos[norm(name.trim())] : undefined;

const INK = "var(--ink)";
export const SHOPS: Record<Shop, { label: string; mark: Mark }> = {
  amazon: { label: "Amazon", mark: { icon: "amazon", color: INK } },
  mercadolibre: { label: "Mercado Libre", mark: { icon: "handshake", color: "#2D3277", tile: "#FFE600" } },
  online: { label: "Tienda en línea", mark: { icon: "package" } },
  physical: { label: "Tienda física", mark: { icon: "store" } },
};

// Matched against the name without accents or capitals; the first hit wins, so the narrower ones come first.
const BRANDS: [RegExp, Mark][] = [
  [/\bnetflix\b/, { icon: "netflix", color: "#E50914" }],
  [/\bspotify\b/, { icon: "spotify", color: "#1DB954" }],
  [/\byoutube\b/, { icon: "youtube", color: "#FF0000" }],
  [/\bhbo\b/, { icon: "hbo", color: INK }],
  [/\b(apple|icloud|itunes)\b/, { icon: "apple", color: INK }],
  [/\buber ?eats\b/, { icon: "ubereats", color: "#06C167" }],
  [/\buber\b/, { icon: "uber", color: INK }],
  [/\bmc ?donald'?s?\b/, { icon: "mcdonalds", color: "#E5A300" }],
  [/\bburger king\b/, { icon: "burgerking", color: "#D62300" }],
  [/\bstarbucks\b/, { icon: "starbucks", color: "#00704A" }],
  [/\bgithub\b/, { icon: "github", color: INK }],
  [/\b(openai|chatgpt)\b/, { icon: "openai", color: INK }],
  [/\b(claude|anthropic)\b/, { icon: "claude", color: "#D97757" }],
  [/\bsteam\b/, { icon: "steam", color: INK }],
  [/\bplaystation\b/, { icon: "playstation", color: "#0070D1" }],
  [/\bgoogle\b/, { icon: "google", color: "#4285F4" }],
  [/\bpaypal\b/, { icon: "paypal", color: "#0070E0" }],
  [/\bwalmart\b/, { icon: "walmart", color: "#0071CE" }],
  [/\b(merpago|mercado ?pago)\b/, { icon: "handshake", color: "#009EE3" }],
  [/\boxxo\b/, { icon: "store", color: "#DA291C" }],
];
const KINDS: [RegExp, string][] = [
  [/\b(tickets?|boletos?|conciertos?|cine|cinepolis|cinemex|teatro|eventos?|ticketmaster)\b/, "ticket"],
  [/\b(gta|xbox|nintendo|(video)?juegos?)\b/, "gamepad"],
  [/\b(gym|gimnasio|smart ?fit|fitness|deportes?)\b/, "gym"],
  [/\b(gasolin\w*|pemex)\b/, "fuel"],
  [/\b(vuelos?|hotel\w*|viajes?|aeromexico|volaris|viva ?aerobus|airbnb)\b/, "plane"],
  [/\b(transporte|didi|taxi|camion|autobus|metro|ado)\b/, "bus"],
  [/\b(auto|coche|estacionamiento|taller)\b/, "car"],
  [/\b(cafe|cafeteria|coffee)\b/, "coffee"],
  [/\b(minisuper|abarrotes|7 ?eleven|circle k)\b/, "store"],
  [/\b(super|supermercado|soriana|chedraui|bodega aurrera|costco|sams?|heb|la comer|despensa)\b/, "basket"],
  [/\b(restaurant\w*|comidas?|tacos?|taqueria|pizz\w+|sushi|salads?|pollo|antojos?|cenas?|desayunos?|hamburguesas?|burger|alimentacion|agua de|jugos?)\b/, "fork"],
  [/\b(farmacias?|salud|doctora?|medic\w+|hospital|dentista|laboratorio)\b/, "pill"],
  [/\b(cuidado|belleza|barber\w*|peluqueria|estetica)\b/, "scissors"],
  [/\b(ropa|zapat\w+|tenis|moda|shein|zara|liverpool)\b/, "shirt"],
  [/\b(internet|telcel|telmex|izzi|totalplay|megacable|telefon\w+|celular|recargas?)\b/, "wifi"],
  [/\b(plataformas?|streaming|prime video|disney|max|vix|crunchyroll)\b/, "tv"],
  [/\b(suscripci\w+)\b/, "repeat"],
  [/\b(tecnologia|electronica|computo|software|laptop)\b/, "laptop"],
  [/\b(luz|cfe|electricidad|servicios?|gas)\b/, "bolt"],
  [/\b(renta|vivienda|casa|hogar|hipoteca|muebles)\b/, "house"],
  [/\b(escuela|colegiatura|universidad|cursos?|libros?|libreria|educacion)\b/, "book"],
  [/\b(mascotas?|veterinari\w+|perros?|gatos?)\b/, "paw"],
  [/\b(regalos?|navidad)\b/, "gift"],
  [/\b(ahorros?|apartados?)\b/, "piggy"],
  [/\b(inversion\w*|cetes)\b/, "chart"],
  [/\b(deudas?|prestamos?|tarjetas?|credito)\b/, "card"],
  [/\b(familia\w*|hijos?)\b/, "users"],
  [/\b(trabajo|nomina|sueldo|salario|freelance|honorarios)\b/, "briefcase"],
  [/\b(ingresos?|starting balances|saldo inicial)\b/, "cash"],
];

export interface Marked { name: string | null; category?: string | null; shop?: Shop | null; amount?: number; fallback?: string }
export const markOf = (of: Marked): Mark => ({ ...iconOf(of), name: of.name ?? undefined });
function iconOf({ name, category, shop, amount = 0, fallback }: Marked): Mark {
  const text = norm(name ?? "");
  const brand = BRANDS.find(([re]) => re.test(text))?.[1];
  if (shop === "amazon" || shop === "mercadolibre") return SHOPS[shop].mark;
  if (brand) return brand;
  if (shop) return SHOPS[shop].mark;
  const kind = (t: string) => KINDS.find(([re]) => re.test(t))?.[1];
  return { icon: kind(text) ?? kind(norm(category ?? "")) ?? fallback ?? (amount > 0 ? "cash" : "bag") };
}
