/**
 * Date Filter Utilities for Super Farm
 * Supports Daily (Harian), Weekly (Mingguan), Monthly (Bulanan), and Custom date ranges.
 */

export type PeriodMode = "all" | "daily" | "weekly" | "monthly" | "custom";

export interface DateFilterRange {
  mode: PeriodMode;
  startDate: string | null; // "YYYY-MM-DD"
  endDate: string | null;   // "YYYY-MM-DD"
  label: string;
}

/**
 * Formats a Date object into local "YYYY-MM-DD" string.
 */
export function formatDateIso(d: Date): string {
  const year = d.getFullYear();
  const month = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

/**
 * Parses a "YYYY-MM-DD" string into a Date at midnight local time.
 */
export function parseIsoDate(str: string): Date {
  const parts = str.slice(0, 10).split("-");
  const year = parseInt(parts[0], 10);
  const month = parseInt(parts[1], 10) - 1;
  const day = parseInt(parts[2], 10);
  return new Date(year, month, day);
}

/**
 * Checks whether two dates represent the same calendar day.
 */
export function isSameDay(d1: Date, d2: Date): boolean {
  return (
    d1.getFullYear() === d2.getFullYear() &&
    d1.getMonth() === d2.getMonth() &&
    d1.getDate() === d2.getDate()
  );
}

/**
 * Gets the Monday Date (at midnight) for a given date.
 */
export function getMonday(d: Date): Date {
  const day = d.getDay();
  const diffToMonday = day === 0 ? -6 : 1 - day;
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + diffToMonday);
}

/**
 * Checks whether two dates are in the same ISO calendar week (Monday to Sunday).
 */
export function isSameWeek(d1: Date, d2: Date): boolean {
  return isSameDay(getMonday(d1), getMonday(d2));
}

/**
 * Checks whether two dates are in the same calendar month and year.
 */
export function isSameMonth(d1: Date, d2: Date): boolean {
  return d1.getFullYear() === d2.getFullYear() && d1.getMonth() === d2.getMonth();
}

/**
 * Formats a single date into concise localized string.
 * Example (id): "24 Nov 2026"
 * Example (en): "24 Nov 2026"
 */
export function formatDisplayDate(d: Date, locale: string = "id"): string {
  const dateLocale = locale === "id" ? "id-ID" : "en-GB";
  return new Intl.DateTimeFormat(dateLocale, {
    day: "numeric",
    month: "short",
    year: "numeric",
  }).format(d);
}

/**
 * Formats a month into readable string.
 * Example (id): "November 2026"
 * Example (en): "November 2026"
 */
export function formatDisplayMonth(d: Date, locale: string = "id"): string {
  const dateLocale = locale === "id" ? "id-ID" : "en-GB";
  return new Intl.DateTimeFormat(dateLocale, {
    month: "long",
    year: "numeric",
  }).format(d);
}

/**
 * Returns date filter range for "All Time".
 */
export function getAllRange(locale: string = "id"): DateFilterRange {
  return {
    mode: "all",
    startDate: null,
    endDate: null,
    label: locale === "id" ? "Semua Waktu" : "All Time",
  };
}

/**
 * Returns date filter range for a single day.
 */
export function getDailyRange(refDate: Date = new Date(), locale: string = "id"): DateFilterRange {
  const dateStr = formatDateIso(refDate);
  const today = new Date();
  const isToday = isSameDay(refDate, today);

  const formattedDate = formatDisplayDate(refDate, locale);
  let label = formattedDate;
  if (isToday) {
    label = locale === "id" ? `Hari Ini (${formattedDate})` : `Today (${formattedDate})`;
  }

  return {
    mode: "daily",
    startDate: dateStr,
    endDate: dateStr,
    label,
  };
}

/**
 * Returns date filter range for an ISO week (Monday to Sunday).
 */
export function getWeeklyRange(refDate: Date = new Date(), locale: string = "id"): DateFilterRange {
  const day = refDate.getDay();
  // In JS getDay(): 0 is Sunday, 1 is Monday ... 6 is Saturday
  // Monday distance: if Sunday (0) -> -6, else 1 - day
  const diffToMonday = day === 0 ? -6 : 1 - day;
  const monday = new Date(refDate.getFullYear(), refDate.getMonth(), refDate.getDate() + diffToMonday);
  const sunday = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + 6);

  const startStr = formatDateIso(monday);
  const endStr = formatDateIso(sunday);

  const dateLocale = locale === "id" ? "id-ID" : "en-GB";
  const startDayMonth = new Intl.DateTimeFormat(dateLocale, {
    day: "numeric",
    month: "short",
  }).format(monday);
  const endFull = new Intl.DateTimeFormat(dateLocale, {
    day: "numeric",
    month: "short",
    year: "numeric",
  }).format(sunday);

  const today = new Date();
  const isCurrentWeek = isSameWeek(refDate, today);

  let prefix = "";
  if (isCurrentWeek) {
    prefix = locale === "id" ? "Minggu Ini · " : "This Week · ";
  }

  return {
    mode: "weekly",
    startDate: startStr,
    endDate: endStr,
    label: `${prefix}${startDayMonth} - ${endFull}`,
  };
}

/**
 * Returns date filter range for a calendar month.
 */
export function getMonthlyRange(refDate: Date = new Date(), locale: string = "id"): DateFilterRange {
  const year = refDate.getFullYear();
  const month = refDate.getMonth();
  const firstDay = new Date(year, month, 1);
  const lastDay = new Date(year, month + 1, 0);

  const startStr = formatDateIso(firstDay);
  const endStr = formatDateIso(lastDay);

  const today = new Date();
  const isCurrentMonth = isSameMonth(refDate, today);

  const monthLabel = formatDisplayMonth(refDate, locale);
  let prefix = "";
  if (isCurrentMonth) {
    prefix = locale === "id" ? "Bulan Ini · " : "This Month · ";
  }

  return {
    mode: "monthly",
    startDate: startStr,
    endDate: endStr,
    label: `${prefix}${monthLabel}`,
  };
}

/**
 * Returns date filter range for custom date boundaries.
 */
export function getCustomRange(
  startDateStr: string,
  endDateStr: string,
  locale: string = "id",
): DateFilterRange {
  const start = startDateStr ? startDateStr.slice(0, 10) : null;
  const end = endDateStr ? endDateStr.slice(0, 10) : null;

  let label = locale === "id" ? "Rentang Kustom" : "Custom Range";
  if (start && end) {
    const d1 = parseIsoDate(start);
    const d2 = parseIsoDate(end);
    label = `${formatDisplayDate(d1, locale)} - ${formatDisplayDate(d2, locale)}`;
  } else if (start) {
    const d1 = parseIsoDate(start);
    label = locale === "id" ? `Mulai ${formatDisplayDate(d1, locale)}` : `From ${formatDisplayDate(d1, locale)}`;
  } else if (end) {
    const d2 = parseIsoDate(end);
    label = locale === "id" ? `Hingga ${formatDisplayDate(d2, locale)}` : `Until ${formatDisplayDate(d2, locale)}`;
  }

  return {
    mode: "custom",
    startDate: start,
    endDate: end,
    label,
  };
}

/**
 * Shifts a date by a given number of days.
 */
export function shiftDaily(date: Date, deltaDays: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + deltaDays);
}

/**
 * Shifts a date by a given number of weeks (deltaWeeks * 7 days).
 */
export function shiftWeekly(date: Date, deltaWeeks: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + deltaWeeks * 7);
}

/**
 * Shifts a date by a given number of months.
 */
export function shiftMonthly(date: Date, deltaMonths: number): Date {
  return new Date(date.getFullYear(), date.getMonth() + deltaMonths, 1);
}

/**
 * Determines whether a transaction date string matches the active range.
 */
export function isDateInRange(dateStr: string, range: DateFilterRange): boolean {
  if (range.mode === "all") return true;
  if (!dateStr) return false;
  const normalized = dateStr.slice(0, 10);
  if (range.startDate && normalized < range.startDate) {
    return false;
  }
  if (range.endDate && normalized > range.endDate) {
    return false;
  }
  return true;
}

/**
 * Filters any array of items containing a `.date` property according to the range.
 */
export function filterByDateRange<T extends { date: string }>(
  items: T[],
  range: DateFilterRange,
): T[] {
  if (range.mode === "all" || (!range.startDate && !range.endDate)) {
    return items;
  }
  return items.filter((item) => isDateInRange(item.date, range));
}
