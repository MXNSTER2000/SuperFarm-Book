/**
 * Formatting, Date & Duration Utilities for Super Farm
 */

/**
 * Formats a number to Indonesian Rupiah currency string.
 * Example: 1500000 -> "Rp 1.500.000"
 */
export function formatIdr(amount?: number | null): string {
  if (amount === undefined || amount === null || isNaN(amount)) {
    return "Rp 0";
  }
  return new Intl.NumberFormat("id-ID", {
    style: "currency",
    currency: "IDR",
    maximumFractionDigits: 0,
  }).format(amount);
}

/**
 * Formats raw bit counts into Millions with one decimal place.
 * Example: 1248500000 -> "1.248,5 M"
 */
export function formatBits(bits: number): string {
  const inMillions = bits / 1_000_000;
  return `${inMillions.toLocaleString("id-ID", { maximumFractionDigits: 1 })} M`;
}

/**
 * Returns today's date in Asia/Jakarta (UTC+7) timezone formatted as YYYY-MM-DD.
 */
export function getTodayDateStr(): string {
  const now = new Date();
  const jakartaTime = new Date(
    now.getTime() + (7 * 60 + now.getTimezoneOffset()) * 60000,
  );
  return jakartaTime.toISOString().split("T")[0];
}

/**
 * Formats current date for display in the dashboard header.
 * Example: "Friday, 20 November 2026 · Asia/Jakarta"
 */
export function getFormattedHeaderDate(): string {
  const dateStr = new Intl.DateTimeFormat("en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "Asia/Jakarta",
  }).format(new Date());

  return `${dateStr} · Asia/Jakarta`;
}

/**
 * Calculates remaining integer days until a given end date.
 */
export function calculateDaysLeft(endDateStr: string): number {
  const end = new Date(endDateStr + "T23:59:59");
  const now = new Date();
  const diffTime = end.getTime() - now.getTime();
  return Math.ceil(diffTime / (1000 * 60 * 60 * 24));
}

/**
 * Formats a buff's remaining time into a concise human-readable countdown string.
 * Example: "2d 4h left", "18h left", "Expired"
 */
export function calculateBuffTimeRemaining(expiresAtStr: string): string {
  const exp = new Date(expiresAtStr);
  const now = new Date();
  const diffMs = exp.getTime() - now.getTime();
  if (diffMs <= 0) return "Expired";
  const hours = Math.floor(diffMs / (1000 * 60 * 60));
  const days = Math.floor(hours / 24);
  if (days > 0) return `${days}d ${hours % 24}h left`;
  return `${hours}h left`;
}

/**
 * Checks whether a buff expires within the next 7 days.
 */
export function isExpiringSoon(expiresAtStr: string): boolean {
  const exp = new Date(expiresAtStr);
  const now = new Date();
  const diffMs = exp.getTime() - now.getTime();
  const sevenDaysMs = 7 * 24 * 60 * 60 * 1000;
  return diffMs > 0 && diffMs <= sevenDaysMs;
}

/**
 * Checks whether an expiration timestamp has already passed.
 */
export function isExpired(expiresAtStr: string): boolean {
  const exp = new Date(expiresAtStr);
  const now = new Date();
  return exp.getTime() <= now.getTime();
}

/**
 * Calculates percentage of duration elapsed (0 to 100) for visual progress bars.
 */
export function getBuffProgress(startedAtStr: string, expiresAtStr: string): number {
  const start = new Date(startedAtStr).getTime();
  const exp = new Date(expiresAtStr).getTime();
  const now = new Date().getTime();
  if (exp <= start) return 100;
  const elapsed = now - start;
  const total = exp - start;
  return Math.min(100, Math.max(0, Math.round((elapsed / total) * 100)));
}

/**
 * Robustly converts any SurrealDB record ID (object or string) into a clean string.
 */
export function toIdString(id: any): string {
  if (!id) return "";
  if (typeof id === "string") return id;
  if (typeof id === "object") {
    if (typeof id.id === "string") return id.id;
    if (id.id && typeof id.id.String === "string") return id.id.String;
    return JSON.stringify(id);
  }
  return String(id);
}
