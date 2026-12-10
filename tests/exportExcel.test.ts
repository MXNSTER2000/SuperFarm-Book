import { test, describe } from 'node:test';
import assert from 'node:assert';
import { buildExcelWorkbook } from '../src/lib/exportExcel.ts';
import type { GameOption, BitFarmSummary, Income, Expense, Account, Buff, Subscription } from '../src/lib/types.ts';

describe('Excel Export Engine Unit Tests', () => {
  const mockGame: GameOption = {
    id: 'dsr',
    name: 'Digimon Super Rumble',
    sub: 'DSR · 4 Bots',
    code: 'DSR · Bits',
    initial: 'D',
    active: true,
  };

  const mockSummary: BitFarmSummary = {
    total_bits: 75_000_000,
    total_bits_sold: 50_000_000,
    total_bits_unsold: 25_000_000,
    total_income_idr: 1_125_000,
    total_expenses_idr: 250_000,
    net_profit_idr: 875_000,
    expiring_buffs_count: 1,
    active_subscriptions_count: 2,
    last_used_rate: 15_000,
  };

  const mockIncome: Income[] = [
    {
      id: 'inc:1',
      date: '2026-11-20',
      session_label: 'Morning Grind Session',
      bits: 50_000_000,
      rate_per_million: 15_000,
      notes: 'Sold to buyer A',
      created_at: '2026-11-20T10:00:00Z',
    },
    {
      id: 'inc:2',
      date: '2026-11-21',
      session_label: 'Night Shift Session',
      bits: 25_000_000,
      rate_per_million: 15_000,
      notes: 'Reserved in bank',
      created_at: '2026-11-21T10:00:00Z',
    },
  ];

  const mockExpenses: Expense[] = [
    {
      id: 'exp:1',
      date: '2026-11-20',
      label: 'Proxy Dedicated 1 Month',
      amount_idr: 150_000,
      notes: 'Proxy 4 ports',
      created_at: '2026-11-20T10:00:00Z',
    },
    {
      id: 'exp:2',
      date: '2026-11-21',
      label: 'Bot VIP License Renewal',
      amount_idr: 100_000,
      notes: 'License #992',
      created_at: '2026-11-21T10:00:00Z',
    },
  ];

  const mockAccounts: Account[] = [
    {
      id: 'acc:1',
      name: 'Bot_Agumon_01',
      category: 'MAIN_FARM',
      notes: 'Dungeon farmer',
    },
    {
      id: 'acc:2',
      name: 'Mule_Store_02',
      category: 'STOCK',
      notes: 'Item mule',
    },
  ];

  const mockBuffs: Buff[] = [
    {
      id: 'buff:1',
      account_id: 'acc:1',
      name: 'Exp 200% Booster',
      period: '24h',
      started_at: '2026-11-20T00:00:00Z',
      expires_at: '2026-11-25T12:00:00Z',
    },
  ];

  const mockSubscriptions: Subscription[] = [
    {
      id: 'sub:1',
      account_id: 'acc:1',
      name: 'VIP Membership',
      start_date: '2026-11-01',
      end_date: '2026-12-01',
      cost_idr: 50_000,
    },
  ];

  test('buildExcelWorkbook creates all 4 expected sheets with proper order', async () => {
    const wb = await buildExcelWorkbook({
      game: mockGame,
      summary: mockSummary,
      income: mockIncome,
      expenses: mockExpenses,
      accounts: mockAccounts,
      buffs: mockBuffs,
      subscriptions: mockSubscriptions,
    });

    const sheetNames = wb.worksheets.map((s) => s.name);
    assert.deepStrictEqual(sheetNames, [
      'Executive Summary',
      'Income & Sales',
      'Expenses',
      'Accounts & Bots',
    ]);
  });

  test('Income & Sales sheet generates dynamic formulas and total SUM', async () => {
    const wb = await buildExcelWorkbook({
      game: mockGame,
      summary: mockSummary,
      income: mockIncome,
      expenses: mockExpenses,
      accounts: mockAccounts,
      buffs: mockBuffs,
      subscriptions: mockSubscriptions,
    });

    const sheetIncome = wb.getWorksheet('Income & Sales');
    assert.ok(sheetIncome);

    // Row 2 (first income row) formula for IDR amount
    const row2Amount = sheetIncome.getCell('E2').value as any;
    assert.ok(row2Amount && typeof row2Amount === 'object');
    assert.strictEqual(row2Amount.formula, 'IF(D2>0, (C2/1000000)*D2, 0)');
    assert.strictEqual(row2Amount.result, 750000);

    // Total row (row 4) SUM formulas
    const totalBits = sheetIncome.getCell('C4').value as any;
    assert.strictEqual(totalBits.formula, 'SUM(C2:C3)');
    assert.strictEqual(totalBits.result, 75000000);

    const totalIdr = sheetIncome.getCell('E4').value as any;
    assert.strictEqual(totalIdr.formula, 'SUM(E2:E3)');
    assert.strictEqual(totalIdr.result, 1125000);
  });

  test('Expenses sheet generates dynamic SUM formula', async () => {
    const wb = await buildExcelWorkbook({
      game: mockGame,
      summary: mockSummary,
      income: mockIncome,
      expenses: mockExpenses,
      accounts: mockAccounts,
      buffs: mockBuffs,
      subscriptions: mockSubscriptions,
    });

    const sheetExpenses = wb.getWorksheet('Expenses');
    assert.ok(sheetExpenses);

    const totalExpense = sheetExpenses.getCell('D4').value as any;
    assert.strictEqual(totalExpense.formula, 'SUM(D2:D3)');
    assert.strictEqual(totalExpense.result, 250000);
  });

  test('Executive Summary sheet cross-references sheets and calculates Net Profit', async () => {
    const wb = await buildExcelWorkbook({
      game: mockGame,
      summary: mockSummary,
      income: mockIncome,
      expenses: mockExpenses,
      accounts: mockAccounts,
      buffs: mockBuffs,
      subscriptions: mockSubscriptions,
    });

    const sheetSummary = wb.getWorksheet('Executive Summary');
    assert.ok(sheetSummary);

    // Gross Revenue cell C9 references Income & Sales total (row 4)
    const grossRev = sheetSummary.getCell('C9').value as any;
    assert.strictEqual(grossRev.formula, "'Income & Sales'!E4");
    assert.strictEqual(grossRev.result, 1125000);

    // Total Expenses cell C10 references Expenses total (row 4)
    const expCell = sheetSummary.getCell('C10').value as any;
    assert.strictEqual(expCell.formula, "'Expenses'!D4");
    assert.strictEqual(expCell.result, 250000);

    // Net Profit cell C11
    const netProfit = sheetSummary.getCell('C11').value as any;
    assert.strictEqual(netProfit.formula, 'C9-C10');
    assert.strictEqual(netProfit.result, 875000);

    // Profit Margin cell C12
    const margin = sheetSummary.getCell('C12').value as any;
    assert.strictEqual(margin.formula, 'IF(C9>0, C11/C9, 0)');
  });

  test('Empty tables never produce circular references or self-summing cells', async () => {
    const wb = await buildExcelWorkbook({
      game: mockGame,
      summary: {
        total_bits: 0,
        total_income_idr: 0,
        total_expenses_idr: 0,
        net_profit_idr: 0,
        expiring_buffs_count: 0,
        active_subscriptions_count: 0,
        last_used_rate: 15_000,
      },
      income: [],
      expenses: [],
      accounts: [],
      buffs: [],
      subscriptions: [],
    });

    const sheetIncome = wb.getWorksheet('Income & Sales')!;
    const sheetExpenses = wb.getWorksheet('Expenses')!;
    const sheetAccounts = wb.getWorksheet('Accounts & Bots')!;
    const sheetSummary = wb.getWorksheet('Executive Summary')!;

    // In Income & Sales: Row 2 is placeholder, Row 3 is TOTAL
    const incTotalBits = sheetIncome.getCell('C3').value as any;
    assert.strictEqual(incTotalBits.formula, 'SUM(C2:C2)');

    const incTotalIdr = sheetIncome.getCell('E3').value as any;
    assert.strictEqual(incTotalIdr.formula, 'SUM(E2:E2)');

    // In Expenses: Row 2 is placeholder, Row 3 is TOTAL
    const expTotal = sheetExpenses.getCell('D3').value as any;
    assert.strictEqual(expTotal.formula, 'SUM(D2:D2)');

    // In Accounts: Row 2 is placeholder, Row 3 is TOTAL
    const accTotal = sheetAccounts.getCell('H3').value as any;
    assert.strictEqual(accTotal.formula, 'SUM(H2:H2)');

    // Verify all worksheets for circular references (no cell formula references its own coordinate)
    for (const sheet of wb.worksheets) {
      sheet.eachRow((row, rowNumber) => {
        row.eachCell((cell, colNumber) => {
          if (cell.value && typeof cell.value === 'object' && 'formula' in cell.value) {
            const cellAddr = cell.address; // e.g. "C2"
            const formula = (cell.value as any).formula;
            // Formula must not contain its own cell address as a reference
            const selfRefRegex = new RegExp(`\\b${cellAddr}\\b`);
            assert.ok(
              !selfRefRegex.test(formula),
              `Circular reference detected in ${sheet.name} ${cellAddr}: ${formula}`,
            );
          }
        });
      });
    }
  });

  test('Multi-currency & dynamic unit divisor works for RF Online 1B scale', async () => {
    const rfGame: GameOption = {
      id: 'rf',
      name: 'RF Online',
      code: 'RF · Race/Gold',
      initial: 'R',
      currency_name: 'Disena',
      available_currencies: ['Disena', 'Dalant', 'CP', 'Gold'],
      factions: [
        { name: 'Bellato', currency: 'Dalant' },
        { name: 'Cora', currency: 'Disena' },
      ],
      unit_label: 'B',
      unit_divisor: 1_000_000_000,
      rate_unit_label: '1B',
      default_rate: 25_000,
    };

    const wb = await buildExcelWorkbook({
      game: rfGame,
      summary: {
        total_bits: 2_000_000_000,
        total_bits_sold: 2_000_000_000,
        total_bits_unsold: 0,
        total_income_idr: 50_000,
        total_expenses_idr: 0,
        net_profit_idr: 50_000,
        expiring_buffs_count: 0,
        active_subscriptions_count: 0,
        last_used_rate: 25_000,
      },
      income: [
        {
          id: 'inc:rf1',
          date: '2026-12-10',
          session_label: 'Cora Chip Breaker',
          bits: 2_000_000_000,
          rate_per_million: 25_000,
          currency: 'Disena',
          created_at: '2026-12-10T00:00:00Z',
        },
      ],
      expenses: [],
      accounts: [
        {
          id: 'acc:rf1',
          name: 'Cora-01',
          faction: 'Cora',
          category: 'active',
          active: true,
          created_at: '2026-12-10T00:00:00Z',
        },
      ],
      buffs: [],
      subscriptions: [],
    });

    const sheetIncome = wb.getWorksheet('Income & Sales')!;
    const row2Amount = sheetIncome.getCell('E2').value as any;
    assert.strictEqual(row2Amount.formula, 'IF(D2>0, (C2/1000000000)*D2, 0)');
    assert.strictEqual(row2Amount.result, 50_000);
    assert.strictEqual(sheetIncome.getCell('H2').value, 'Disena');

    const sheetAccounts = wb.getWorksheet('Accounts & Bots')!;
    assert.strictEqual(sheetAccounts.getCell('I2').value, 'Cora');
  });
});
