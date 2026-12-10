import { test, describe } from 'node:test';
import assert from 'node:assert';
import {
  formatIdr,
  formatBits,
  formatCurrencyUnits,
  formatNumberDots,
  parseDotsToNumber,
  calculateDaysLeft,
  calculateDaysLeftStr,
  calculateBuffTimeRemaining,
  isExpiringSoon,
  isExpired,
  getTodayDateStr,
  getFormattedHeaderDate,
  toIdString,
  toRecordKey,
} from '../src/lib/formatters.ts';

describe('Formatters and Utilities Unit Tests', () => {
  test('formatIdr formats numbers properly and handles null/undefined', () => {
    assert.match(formatIdr(15000), /15\.000/);
    assert.match(formatIdr(0), /0/);
    assert.match(formatIdr(null), /0/);
    assert.match(formatIdr(undefined), /0/);
  });

  test('formatBits formats large numbers into Millions with locale awareness', () => {
    assert.strictEqual(formatBits(50_000_000, 'id'), '50 M');
    assert.strictEqual(formatBits(1_500_000, 'id'), '1,5 M');
    assert.strictEqual(formatBits(1_500_000, 'en'), '1.5 M');
  });

  test('formatCurrencyUnits supports custom unit divisors and labels across games', () => {
    assert.strictEqual(formatCurrencyUnits(2_500_000_000, 'en', 1_000_000_000, 'B'), '2.5 B');
    assert.strictEqual(formatCurrencyUnits(2_500_000_000, 'id', 1_000_000_000, 'B'), '2,5 B');
    assert.strictEqual(formatCurrencyUnits(750_000, 'id', 1_000, 'K'), '750 K');
    assert.strictEqual(formatCurrencyUnits(2500, 'id', 1, ''), '2.500');
  });

  test('toIdString extracts ids from diverse SurrealDB representations', () => {
    assert.strictEqual(toIdString('account_123'), 'account_123');
    assert.strictEqual(toIdString({ id: 'xyz' }), 'xyz');
    assert.strictEqual(
      toIdString({ tb: 'account', id: { String: 'rec_456' } }),
      'rec_456',
    );
    assert.strictEqual(toIdString(null), '');
    assert.strictEqual(toIdString(undefined), '');
  });

  test('toRecordKey strips table prefixes and angle brackets', () => {
    assert.strictEqual(toRecordKey('account:abc', 'account'), 'abc');
    assert.strictEqual(toRecordKey('account:⟨abc⟩', 'account'), 'abc');
    assert.strictEqual(toRecordKey('⟨abc⟩', 'account'), 'abc');
    assert.strictEqual(toRecordKey('abc', 'account'), 'abc');
  });

  test('getTodayDateStr uses local calendar fields', () => {
    const local = new Date(2026, 10, 20, 23, 59, 59);
    assert.strictEqual(getTodayDateStr(local), '2026-11-20');
  });

  test('getFormattedHeaderDate supports both Indonesian and English locales', () => {
    const date = new Date(2026, 10, 20, 12, 0, 0);

    const formattedEn = getFormattedHeaderDate(date, 'en');
    assert.match(formattedEn, /Friday/);
    assert.match(formattedEn, /20 November 2026/);

    const formattedId = getFormattedHeaderDate(date, 'id');
    assert.match(formattedId, /Jumat/);
    assert.match(formattedId, /20 November 2026/);
  });

  test('calculateDaysLeft and calculateDaysLeftStr correctly calculate remaining days', () => {
    const futureDate = new Date();
    futureDate.setDate(futureDate.getDate() + 5);
    const dateStr = futureDate.toISOString().split('T')[0];
    const left = calculateDaysLeft(dateStr);
    assert.ok(left >= 4 && left <= 6);

    const leftStrId = calculateDaysLeftStr(dateStr, new Date(), 'id');
    assert.match(leftStrId, /hari tersisa/);

    const leftStrEn = calculateDaysLeftStr(dateStr, new Date(), 'en');
    assert.match(leftStrEn, /d left/);
  });

  test('calculateBuffTimeRemaining supports Indonesian and English translations', () => {
    const now = new Date('2026-11-20T00:00:00.000Z');

    // English
    assert.strictEqual(
      calculateBuffTimeRemaining('2026-11-22T04:00:00.000Z', now, 'en'),
      '2d 4h left',
    );
    assert.strictEqual(
      calculateBuffTimeRemaining('2026-11-19T00:00:00.000Z', now, 'en'),
      'Expired',
    );

    // Indonesian
    assert.strictEqual(
      calculateBuffTimeRemaining('2026-11-22T04:00:00.000Z', now, 'id'),
      '2h 4j tersisa',
    );
    assert.strictEqual(
      calculateBuffTimeRemaining('2026-11-19T00:00:00.000Z', now, 'id'),
      'Kedaluwarsa',
    );
  });

  test('isExpired detects past dates', () => {
    const past = new Date(Date.now() - 10000).toISOString();
    assert.strictEqual(isExpired(past), true);

    const future = new Date(Date.now() + 1000000).toISOString();
    assert.strictEqual(isExpired(future), false);
  });

  test('isExpiringSoon detects items within 7 days', () => {
    const in3Days = new Date(Date.now() + 3 * 24 * 60 * 60 * 1000).toISOString();
    assert.strictEqual(isExpiringSoon(in3Days), true);

    const in20Days = new Date(Date.now() + 20 * 24 * 60 * 60 * 1000).toISOString();
    assert.strictEqual(isExpiringSoon(in20Days), false);
  });

  test('formatNumberDots and parseDotsToNumber format and parse thousand dots correctly', () => {
    assert.strictEqual(formatNumberDots(100000), '100.000');
    assert.strictEqual(formatNumberDots(10000), '10.000');
    assert.strictEqual(formatNumberDots(1500000), '1.500.000');
    assert.strictEqual(formatNumberDots('100000'), '100.000');
    assert.strictEqual(formatNumberDots(0), '0');
    assert.strictEqual(formatNumberDots(''), '');
    assert.strictEqual(formatNumberDots(null), '');
    assert.strictEqual(formatNumberDots(undefined), '');

    assert.strictEqual(parseDotsToNumber('100.000'), 100000);
    assert.strictEqual(parseDotsToNumber('10.000'), 10000);
    assert.strictEqual(parseDotsToNumber('1.500.000'), 1500000);
    assert.strictEqual(parseDotsToNumber(''), 0);
    assert.strictEqual(parseDotsToNumber(null), 0);
  });
});
