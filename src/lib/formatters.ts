/**
 * Formatting, Date & Duration Utilities for Super Farm
 */
import type { RecordIdLike } from "./types.js";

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
 * Returns the given instant's date in the machine's local timezone
 * formatted as YYYY-MM-DD.
 */
export function getTodayDateStr(now: Date = new Date()): string {
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

/**
 * Formats current date for display in the dashboard header, using the
 * machine's local timezone.
 * Example: "Friday, 20 November 2026 · Asia/Jakarta"
 */
export function getFormattedHeaderDate(now: Date = new Date()): string {
  const dateStr = new Intl.DateTimeFormat("en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
  }).format(now);

  const timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  return timeZone ? `${dateStr} · ${timeZone}` : dateStr;
}

/**
 * Calculates remaining integer days until a given end date.
 */
export function calculateDaysLeft(
  endDateStr: string,
  now: Date = new Date(),
): number {
  const end = new Date(endDateStr + "T23:59:59");
  const diffTime = end.getTime() - now.getTime();
  return Math.ceil(diffTime / (1000 * 60 * 60 * 24));
}

/**
 * Formats a buff's remaining time into a concise human-readable countdown string.
 * Example: "2d 4h left", "18h left", "Expired"
 */
export function calculateBuffTimeRemaining(
  expiresAtStr: string,
  now: Date = new Date(),
): string {
  const exp = new Date(expiresAtStr);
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
export function isExpiringSoon(
  expiresAtStr: string,
  now: Date = new Date(),
): boolean {
  const exp = new Date(expiresAtStr);
  const diffMs = exp.getTime() - now.getTime();
  const sevenDaysMs = 7 * 24 * 60 * 60 * 1000;
  return diffMs > 0 && diffMs <= sevenDaysMs;
}

/**
 * Checks whether an expiration timestamp has already passed.
 */
export function isExpired(
  expiresAtStr: string,
  now: Date = new Date(),
): boolean {
  const exp = new Date(expiresAtStr);
  return exp.getTime() <= now.getTime();
}

/**
 * Robustly converts any SurrealDB record ID (object or string) into a clean string.
 */
export function toIdString(id: RecordIdLike | undefined): string {
  if (!id) return "";
  if (typeof id === "string") return id;
  if (typeof id === "object") {
    if (typeof id.id === "string") return id.id;
    if (id.id && typeof id.id.String === "string") return id.id.String;
    return JSON.stringify(id);
  }
  return String(id);
}

/**
 * Normalizes a SurrealDB record ID to its bare key, without the table prefix
 * or decorative angle brackets. Example: "account:⟨abc⟩" -> "abc".
 */
export function toRecordKey(id: RecordIdLike | undefined, table?: string): string {
  let value = toIdString(id).trim();
  if (table && value.startsWith(`${table}:`)) {
    value = value.slice(table.length + 1);
  }
  return value.replace(/^⟨|⟩$/g, "");
}
