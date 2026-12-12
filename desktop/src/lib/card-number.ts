const fourDigits = /^[0-9]{4}$/;

export function parseLastFour(value: string): string | null {
  if (!value) return null;
  if (!fourDigits.test(value)) throw new Error("Escribe solo los últimos 4 dígitos o deja el campo vacío.");
  return value;
}

export function cardLabel(name: string, lastFour?: string | null): string {
  return lastFour && fourDigits.test(lastFour) ? `${name} · •••• ${lastFour}` : name;
}
