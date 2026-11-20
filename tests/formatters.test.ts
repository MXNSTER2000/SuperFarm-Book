import { test, describe } from 'node:test';
import assert from 'node:assert';
import {
  formatIdr,
  formatBits,
  calculateDaysLeft,
  calculateBuffTimeRemaining,
  isExpiringSoon,
  isExpired,
  getBuffProgress,
  toIdString,
} from '../src/lib/formatters.ts';

describe('Formatters and Utilities Unit Tests', () => {
  test('formatIdr formats numbers properly and handles null/undefined', () => {
    assert.match(formatIdr(15000), /15\.000/);
    assert.match(formatIdr(0), /0/);
    assert.match(formatIdr(null), /0/);
    assert.match(formatIdr(undefined), /0/);
  });

  test('formatBits formats large numbers into Millions', () => {
    assert.strictEqual(formatBits(50_000_000), '50 M');
    assert.strictEqual(formatBits(1_500_000), '1,5 M');
  });

  test('toIdString extracts ids from diverse SurrealDB representations', () => {
    // 1. Plain string
    assert.strictEqual(toIdString('account_123'), 'account_123');

    // 2. Object with string id
    assert.strictEqual(toIdString({ id: 'xyz' }), 'xyz');

    // 3. Object with nested String id (SurrealDB RecordId JSON)
    assert.strictEqual(toIdString({ tb: 'account', id: { String: 'rec_456' } }), 'rec_456');

    // 4. Null / undefined
    assert.strictEqual(toIdString(null), '');
    assert.strictEqual(toIdString(undefined), '');
  });

  test('calculateDaysLeft correctly calculates remaining days', () => {
    const futureDate = new Date();
    futureDate.setDate(futureDate.getDate() + 5);
    const dateStr = futureDate.toISOString().split('T')[0];
    const left = calculateDaysLeft(dateStr);
    assert.ok(left >= 4 && left <= 6);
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

  test('getBuffProgress calculates elapsed percentage', () => {
    const start = new Date(Date.now() - 50000).toISOString();
    const end = new Date(Date.now() + 50000).toISOString();
    const prog = getBuffProgress(start, end);
    assert.ok(prog >= 45 && prog <= 55);
  });
});
