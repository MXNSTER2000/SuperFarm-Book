import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import {
  formatDateIso,
  parseIsoDate,
  isSameDay,
  isSameWeek,
  isSameMonth,
  getAllRange,
  getDailyRange,
  getWeeklyRange,
  getMonthlyRange,
  getCustomRange,
  shiftDaily,
  shiftWeekly,
  shiftMonthly,
  isDateInRange,
  filterByDateRange,
} from '../src/lib/dateFilter.ts';

describe('Date Filter Utilities Tests', () => {
  it('formatDateIso and parseIsoDate format and parse properly', () => {
    const d = new Date(2026, 10, 24); // Nov 24, 2026
    const iso = formatDateIso(d);
    assert.equal(iso, '2026-11-24');

    const parsed = parseIsoDate('2026-11-24');
    assert.equal(parsed.getFullYear(), 2026);
    assert.equal(parsed.getMonth(), 10);
    assert.equal(parsed.getDate(), 24);
  });

  it('isSameDay accurately checks calendar days', () => {
    const d1 = new Date(2026, 10, 24, 8, 30);
    const d2 = new Date(2026, 10, 24, 23, 59);
    const d3 = new Date(2026, 10, 25, 0, 1);
    assert.equal(isSameDay(d1, d2), true);
    assert.equal(isSameDay(d1, d3), false);
  });

  it('getDailyRange creates 1-day range for given date', () => {
    const d = new Date(2026, 10, 20); // 2026-11-20
    const range = getDailyRange(d, 'id');
    assert.equal(range.mode, 'daily');
    assert.equal(range.startDate, '2026-11-20');
    assert.equal(range.endDate, '2026-11-20');
  });

  it('getWeeklyRange calculates Monday through Sunday ISO week', () => {
    // 2026-11-24 is a Tuesday
    const tuesday = new Date(2026, 10, 24);
    const range = getWeeklyRange(tuesday, 'id');
    assert.equal(range.mode, 'weekly');
    // Monday is Nov 23, Sunday is Nov 29
    assert.equal(range.startDate, '2026-11-23');
    assert.equal(range.endDate, '2026-11-29');

    // Test Sunday (Nov 29, 2026) -> should still be the same week
    const sunday = new Date(2026, 10, 29);
    const sundayRange = getWeeklyRange(sunday, 'id');
    assert.equal(sundayRange.startDate, '2026-11-23');
    assert.equal(sundayRange.endDate, '2026-11-29');
    assert.equal(isSameWeek(tuesday, sunday), true);

    // Test Monday (Nov 30, 2026) -> next week
    const nextMonday = new Date(2026, 10, 30);
    const nextRange = getWeeklyRange(nextMonday, 'id');
    assert.equal(nextRange.startDate, '2026-11-30');
    assert.equal(nextRange.endDate, '2026-12-06');
    assert.equal(isSameWeek(tuesday, nextMonday), false);
  });

  it('getMonthlyRange calculates 1st to last day of month including leap years', () => {
    // November 2026 has 30 days
    const nov = new Date(2026, 10, 15);
    const novRange = getMonthlyRange(nov, 'id');
    assert.equal(novRange.mode, 'monthly');
    assert.equal(novRange.startDate, '2026-11-01');
    assert.equal(novRange.endDate, '2026-11-30');

    // February 2024 (leap year) has 29 days
    const leapFeb = new Date(2024, 1, 10);
    const febRange = getMonthlyRange(leapFeb, 'id');
    assert.equal(febRange.startDate, '2024-02-01');
    assert.equal(febRange.endDate, '2024-02-29');
  });

  it('getCustomRange sets start and end bounds', () => {
    const range = getCustomRange('2026-11-10', '2026-11-20', 'id');
    assert.equal(range.mode, 'custom');
    assert.equal(range.startDate, '2026-11-10');
    assert.equal(range.endDate, '2026-11-20');
  });

  it('shiftDaily, shiftWeekly, shiftMonthly navigate correctly', () => {
    const base = new Date(2026, 10, 24); // 2026-11-24
    const prevDay = shiftDaily(base, -1);
    assert.equal(formatDateIso(prevDay), '2026-11-23');
    const nextDay = shiftDaily(base, 1);
    assert.equal(formatDateIso(nextDay), '2026-11-25');

    const nextWeek = shiftWeekly(base, 1);
    assert.equal(formatDateIso(nextWeek), '2026-12-01');

    const prevMonth = shiftMonthly(base, -1);
    assert.equal(formatDateIso(prevMonth), '2026-10-01');
  });

  it('isDateInRange and filterByDateRange filter items accurately', () => {
    const items = [
      { id: 1, date: '2026-11-10', label: 'Item 1' },
      { id: 2, date: '2026-11-24', label: 'Item 2' },
      { id: 3, date: '2026-11-25', label: 'Item 3' },
      { id: 4, date: '2026-12-01', label: 'Item 4' },
    ];

    // All range
    const all = getAllRange();
    assert.equal(filterByDateRange(items, all).length, 4);

    // Daily range (2026-11-24)
    const daily = getDailyRange(new Date(2026, 10, 24));
    const dailyFiltered = filterByDateRange(items, daily);
    assert.equal(dailyFiltered.length, 1);
    assert.equal(dailyFiltered[0].id, 2);

    // Weekly range for 2026-11-24 (Nov 23 to Nov 29)
    const weekly = getWeeklyRange(new Date(2026, 10, 24));
    const weeklyFiltered = filterByDateRange(items, weekly);
    assert.equal(weeklyFiltered.length, 2);
    assert.deepEqual(weeklyFiltered.map((i) => i.id), [2, 3]);

    // Monthly range for November 2026
    const monthly = getMonthlyRange(new Date(2026, 10, 24));
    const monthlyFiltered = filterByDateRange(items, monthly);
    assert.equal(monthlyFiltered.length, 3);
    assert.deepEqual(monthlyFiltered.map((i) => i.id), [1, 2, 3]);

    // Custom range
    const custom = getCustomRange('2026-11-20', '2026-11-30');
    const customFiltered = filterByDateRange(items, custom);
    assert.equal(customFiltered.length, 2);
    assert.deepEqual(customFiltered.map((i) => i.id), [2, 3]);
  });
});
