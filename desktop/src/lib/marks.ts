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

export interface Brand { label: string; test: RegExp; mark: Mark; sub?: boolean; shop?: boolean }
const brand = (label: string, test: RegExp, icon: string, color = INK, where = ""): Brand => ({ label, test, mark: { icon, color }, sub: where.includes("sub"), shop: where.includes("shop") });
// Matched against the name without accents or capitals; the first hit wins, so the narrower ones come first.
// `sub` and `shop` are the forms that offer the brand, in this order.
export const BRANDS: Brand[] = [
  brand("Netflix", /\bnetflix\b/, "netflix", "#E50914", "sub"),
  brand("Spotify", /\bspotify\b/, "spotify", "#1DB954", "sub"),
  brand("YouTube Music", /\byoutube music\b/, "youtubemusic", "#FF0000"),
  brand("YouTube Premium", /\byoutube\b/, "youtube", "#FF0000", "sub"),
  brand("HBO Max", /\bhbo\b/, "hbo", INK, "sub"),
  brand("Prime Video", /\bprime video\b/, "primevideo", "#00A8E1", "sub"),
  brand("Paramount+", /\bparamount\b/, "paramountplus", "#0064FF", "sub"),
  brand("Crunchyroll", /\bcrunchyroll\b/, "crunchyroll", "#FF5E00", "sub"),
  brand("MUBI", /\bmubi\b/, "mubi", INK, "sub"),
  brand("Plex", /\bplex\b/, "plex", "#EBAF00"),
  brand("Twitch", /\btwitch\b/, "twitch", "#9146FF", "sub"),
  brand("Apple TV", /\bapple tv\b/, "appletv", INK, "sub"),
  brand("Apple Music", /\bapple music\b/, "applemusic", "#FA243C", "sub"),
  brand("iCloud", /\bicloud\b/, "apple", INK, "sub"),
  brand("Apple", /\b(apple|itunes)\b/, "apple", INK, "shop"),
  brand("Google One", /\bgoogle (one|drive)\b/, "googledrive", "#4285F4", "sub"),
  brand("Google Gemini", /\bgemini\b/, "googlegemini", "#8E75B2", "sub"),
  brand("ChatGPT", /\b(openai|chatgpt)\b/, "openai", INK, "sub"),
  brand("Claude", /\b(claude|anthropic)\b/, "claude", "#D97757", "sub"),
  brand("Perplexity", /\bperplexity\b/, "perplexity", "#1FB8CD", "sub"),
  brand("Cursor", /\bcursor\b/, "cursor", INK, "sub"),
  brand("GitHub", /\bgithub\b/, "github", INK, "sub"),
  brand("Microsoft 365", /\b(microsoft|office 365)\b/, "microsoft", "#00A4EF", "sub"),
  brand("Notion", /\bnotion\b/, "notion", INK, "sub"),
  brand("Figma", /\bfigma\b/, "figma", "#F24E1E", "sub"),
  brand("Adobe", /\b(adobe|photoshop)\b/, "adobe", "#FF0000", "sub"),
  brand("Canva", /\bcanva\b/, "canva", "#00C4CC", "sub"),
  brand("Dropbox", /\bdropbox\b/, "dropbox", "#0061FF", "sub"),
  brand("Duolingo", /\bduolingo\b/, "duolingo", "#58CC02", "sub"),
  brand("Audible", /\baudible\b/, "audible", "#F8991C", "sub"),
  brand("Strava", /\bstrava\b/, "strava", "#FC4C02", "sub"),
  brand("Discord", /\bdiscord\b/, "discord", "#5865F2", "sub"),
  brand("Patreon", /\bpatreon\b/, "patreon", INK, "sub"),
  brand("LinkedIn", /\blinkedin\b/, "linkedin", "#0A66C2", "sub"),
  brand("Tidal", /\btidal\b/, "tidal"),
  brand("Deezer", /\bdeezer\b/, "deezer", "#A238FF"),
  brand("NordVPN", /\bnord ?vpn\b/, "nordvpn", "#4687FF"),
  brand("1Password", /\b1password\b/, "1password", "#145FE4"),
  brand("Slack", /\bslack\b/, "slack"),
  brand("Zoom", /\bzoom\b/, "zoom", "#0B5CFF"),
  brand("Vercel", /\bvercel\b/, "vercel"),
  brand("Railway", /\brailway\b/, "railway"),
  brand("Hostinger", /\bhostinger\b/, "hostinger", "#673DE6"),
  brand("Cloudflare", /\bcloudflare\b/, "cloudflare", "#F38020"),
  brand("Xbox", /\bxbox\b/, "xbox", "#107C10", "sub"),
  brand("PlayStation", /\b(playstation|ps plus)\b/, "playstation", "#0070D1", "sub"),
  brand("Nintendo", /\bnintendo\b/, "nintendo", "#E60012", "sub"),
  { label: "Amazon", test: /\bamazon\b/, mark: SHOPS.amazon.mark, shop: true },
  { label: "Mercado Libre", test: /\bmercado ?libre\b/, mark: SHOPS.mercadolibre.mark, shop: true },
  brand("Uber Eats", /\buber ?eats\b/, "ubereats", "#06C167", "shop"),
  brand("Uber", /\buber\b/, "uber", INK, "shop"),
  brand("McDonald's", /\bmc ?donald'?s?\b/, "mcdonalds", "#E5A300", "shop"),
  brand("Burger King", /\bburger king\b/, "burgerking", "#D62300", "shop"),
  brand("KFC", /\bkfc\b/, "kfc", "#F40027", "shop"),
  brand("Starbucks", /\bstarbucks\b/, "starbucks", "#00704A", "shop"),
  brand("Walmart", /\bwalmart\b/, "walmart", "#0071CE", "shop"),
  brand("Oxxo", /\boxxo\b/, "store", "#DA291C", "shop"),
  brand("AliExpress", /\baliexpress\b/, "aliexpress", "#FF4747", "shop"),
  brand("eBay", /\bebay\b/, "ebay", "#E53238", "shop"),
  brand("IKEA", /\bikea\b/, "ikea", "#0058A3", "shop"),
  brand("Zara", /\bzara\b/, "zara", INK, "shop"),
  brand("Nike", /\bnike\b/, "nike", INK, "shop"),
  brand("Adidas", /\badidas\b/, "adidas", INK, "shop"),
  brand("Samsung", /\bsamsung\b/, "samsung", "#1428A0"),
  brand("Shell", /\bshell\b/, "shell", "#E5A300", "shop"),
  brand("Airbnb", /\bairbnb\b/, "airbnb", "#FF5A5F", "shop"),
  brand("Aeroméxico", /\baeromexico\b/, "aeromexico", INK, "shop"),
  brand("Steam", /\bsteam\b/, "steam", INK, "shop"),
  brand("Epic Games", /\bepic games\b/, "epicgames", INK, "shop"),
  brand("Roblox", /\broblox\b/, "roblox", INK, "shop"),
  brand("Google", /\bgoogle\b/, "google", "#4285F4"),
  brand("PayPal", /\bpaypal\b/, "paypal", "#0070E0"),
  brand("Mercado Pago", /\b(merpago|mercado ?pago)\b/, "handshake", "#009EE3"),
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

export const brandOf = (name: string | null | undefined): Brand | undefined => { const text = norm(name ?? ""); return BRANDS.find(b => b.test.test(text)); };

export interface Marked { name: string | null; category?: string | null; shop?: Shop | null; amount?: number; fallback?: string }
export const markOf = (of: Marked): Mark => ({ ...iconOf(of), name: of.name ?? undefined });
function iconOf({ name, category, shop, amount = 0, fallback }: Marked): Mark {
  const text = norm(name ?? "");
  const known = brandOf(name);
  if (shop === "amazon" || shop === "mercadolibre") return SHOPS[shop].mark;
  // Amazon and Mercado Libre are shops themselves: choosing another one by hand wins over the name.
  if (known && !(shop && Object.values(SHOPS).some(s => s.mark === known.mark))) return known.mark;
  if (shop) return SHOPS[shop].mark;
  const kind = (t: string) => KINDS.find(([re]) => re.test(t))?.[1];
  return { icon: kind(text) ?? kind(norm(category ?? "")) ?? fallback ?? (amount > 0 ? "cash" : "bag") };
}
