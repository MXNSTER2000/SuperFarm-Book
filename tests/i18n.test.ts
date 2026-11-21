import { test, describe } from 'node:test';
import assert from 'node:assert';
import { idTranslations } from '../src/lib/i18n/id.ts';
import { enTranslations } from '../src/lib/i18n/en.ts';

describe('i18n Localization Unit Tests', () => {
  test('Indonesian and English dictionaries have matching keys (100% symmetric)', () => {
    const idKeys = Object.keys(idTranslations).sort();
    const enKeys = Object.keys(enTranslations).sort();

    assert.strictEqual(
      idKeys.length,
      enKeys.length,
      `Key count mismatch: id has ${idKeys.length}, en has ${enKeys.length}`,
    );

    const missingInEn = idKeys.filter((k) => !(k in enTranslations));
    const missingInId = enKeys.filter((k) => !(k in idTranslations));

    assert.deepStrictEqual(missingInEn, [], 'Keys missing in enTranslations');
    assert.deepStrictEqual(missingInId, [], 'Keys missing in idTranslations');
  });

  test('No dictionary values are empty strings', () => {
    for (const [key, val] of Object.entries(idTranslations)) {
      assert.ok(val && val.trim().length > 0, `idTranslations['${key}'] is empty`);
    }
    for (const [key, val] of Object.entries(enTranslations)) {
      assert.ok(val && val.trim().length > 0, `enTranslations['${key}'] is empty`);
    }
  });

  test('Parameter interpolation works correctly in templates', () => {
    const template = idTranslations['kpi.rateTooltip'];
    assert.ok(template.includes('{rate}'));

    const replaced = template.replace(new RegExp('\\{rate\\}', 'g'), 'Rp 15.000');
    assert.strictEqual(replaced, 'Valuasi aktif: 1.000.000 Bits = Rp 15.000');
  });

  test('English dictionary contains proper counterpart translations', () => {
    assert.strictEqual(idTranslations['common.cancel'], 'Batal');
    assert.strictEqual(enTranslations['common.cancel'], 'Cancel');

    assert.strictEqual(idTranslations['tabs.income'], 'Pemasukan');
    assert.strictEqual(enTranslations['tabs.income'], 'Income');

    assert.strictEqual(idTranslations['tabs.expenses'], 'Pengeluaran');
    assert.strictEqual(enTranslations['tabs.expenses'], 'Expenses');

    assert.strictEqual(idTranslations['tabs.accounts'], 'Akun Bot');
    assert.strictEqual(enTranslations['tabs.accounts'], 'Accounts');

    assert.strictEqual(idTranslations['category.active'], 'Aktif');
    assert.strictEqual(enTranslations['category.active'], 'Active');

    assert.strictEqual(idTranslations['pagination.previous'], 'Sebelumnya');
    assert.strictEqual(enTranslations['pagination.previous'], 'Previous');
    assert.strictEqual(idTranslations['pagination.next'], 'Selanjutnya');
    assert.strictEqual(enTranslations['pagination.next'], 'Next');
  });

  test('Pagination parameter interpolation works correctly', () => {
    const templateShowing = idTranslations['pagination.showing'];
    assert.ok(templateShowing.includes('{from}'));
    assert.ok(templateShowing.includes('{to}'));
    assert.ok(templateShowing.includes('{total}'));

    const replaced = templateShowing
      .replace(new RegExp('\\{from\\}', 'g'), '1')
      .replace(new RegExp('\\{to\\}', 'g'), '25')
      .replace(new RegExp('\\{total\\}', 'g'), '120');

    assert.strictEqual(replaced, 'Menampilkan 1–25 dari 120 data');
  });
});
