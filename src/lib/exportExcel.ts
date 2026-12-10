/**
 * Super Farm - Excel Export Engine
 * Generates an executive-grade, multi-sheet .xlsx workbook with professional styling
 * and dynamic Excel formulas (allowing live user modification in Excel/Google Sheets).
 */
import ExcelJS from "exceljs";
import type {
  GameOption,
  BitFarmSummary,
  Income,
  Expense,
  Account,
  Buff,
  Subscription,
} from "./types.ts";
import { toRecordKey } from "./formatters.ts";

export interface ExportExcelParams {
  game: GameOption;
  profileName?: string;
  summary: BitFarmSummary;
  income: Income[];
  expenses: Expense[];
  accounts: Account[];
  buffs: Buff[];
  subscriptions: Subscription[];
}

export async function buildExcelWorkbook(
  params: ExportExcelParams,
): Promise<ExcelJS.Workbook> {
  const { game, summary, income, expenses, accounts, buffs, subscriptions } =
    params;

  const currencyName = game.currency_name || "Bits";
  const unitDivisor =
    game.unit_divisor && game.unit_divisor > 0 ? game.unit_divisor : 1_000_000;
  const rateUnitLabel = game.rate_unit_label || "1M";
  const hasMultiCurrencies = (game.available_currencies?.length ?? 1) > 1;
  const hasFactions = (game.factions?.length ?? 0) > 0;

  const workbook = new ExcelJS.Workbook();
  workbook.creator = "Super Farm App";
  workbook.lastModifiedBy = "Super Farm App";
  workbook.created = new Date();
  workbook.modified = new Date();

  // Common styling definitions
  const fontHeader: Partial<ExcelJS.Font> = {
    name: "Segoe UI",
    size: 10,
    bold: true,
    color: { argb: "FFFFFFFF" },
  };

  const fillHeader: ExcelJS.Fill = {
    type: "pattern",
    pattern: "solid",
    fgColor: { argb: "FF1E293B" }, // Slate-800 Dark Navy
  };

  const fontData: Partial<ExcelJS.Font> = {
    name: "Segoe UI",
    size: 10,
    color: { argb: "FF0F172A" },
  };

  const fillZebra: ExcelJS.Fill = {
    type: "pattern",
    pattern: "solid",
    fgColor: { argb: "FFF8FAFC" }, // Slate-50 light zebra
  };

  const borderThin: Partial<ExcelJS.Borders> = {
    top: { style: "thin", color: { argb: "FFE2E8F0" } },
    bottom: { style: "thin", color: { argb: "FFE2E8F0" } },
    left: { style: "thin", color: { argb: "FFE2E8F0" } },
    right: { style: "thin", color: { argb: "FFE2E8F0" } },
  };

  const borderTotal: Partial<ExcelJS.Borders> = {
    top: { style: "thin", color: { argb: "FF0F172A" } },
    bottom: { style: "double", color: { argb: "FF0F172A" } },
    left: { style: "thin", color: { argb: "FFE2E8F0" } },
    right: { style: "thin", color: { argb: "FFE2E8F0" } },
  };

  const fontTotal: Partial<ExcelJS.Font> = {
    name: "Segoe UI",
    size: 10,
    bold: true,
    color: { argb: "FF0F172A" },
  };

  const fillTotal: ExcelJS.Fill = {
    type: "pattern",
    pattern: "solid",
    fgColor: { argb: "FFF1F5F9" },
  };

  // =========================================================================
  // SHEET 1: Executive Summary (Created first so it is worksheet index 0)
  // =========================================================================
  const sheetSummary = workbook.addWorksheet("Executive Summary", {
    views: [{ showGridLines: true }],
  });

  // =========================================================================
  // SHEET 2: Income & Sales (Populated first so row references are known)
  // =========================================================================
  const sheetIncome = workbook.addWorksheet("Income & Sales", {
    views: [{ state: "frozen", ySplit: 1 }],
  });

  const incomeColumns = [
    { header: "Date", key: "date", width: 14 },
    { header: "Session / Buyer", key: "session", width: 28 },
    { header: `${currencyName} Farmed`, key: "bits", width: 18 },
    { header: `Rate / ${rateUnitLabel} (IDR)`, key: "rate", width: 18 },
    { header: "Amount (IDR)", key: "amount", width: 20 },
    { header: "Status", key: "status", width: 14 },
    { header: "Notes", key: "notes", width: 32 },
  ];
  if (hasMultiCurrencies) {
    incomeColumns.push({ header: "Currency", key: "currency", width: 14 });
  }
  sheetIncome.columns = incomeColumns;

  // Style header row
  const incomeHeaderRow = sheetIncome.getRow(1);
  incomeHeaderRow.height = 26;
  incomeHeaderRow.eachCell((cell) => {
    cell.font = fontHeader;
    cell.fill = fillHeader;
    cell.alignment = { vertical: "middle", horizontal: "center" };
  });

  // Populate income records
  let incomeCurrentRow = 2;
  const sortedIncome = [...income].sort(
    (a, b) => new Date(a.date).getTime() - new Date(b.date).getTime()
  );

  for (const inc of sortedIncome) {
    const row = sheetIncome.getRow(incomeCurrentRow);
    const bitsVal = Number(inc.bits) || 0;
    const rateVal = inc.rate_per_million ? Number(inc.rate_per_million) : 0;
    const isSold = rateVal > 0;
    const expectedAmount = isSold ? (bitsVal / unitDivisor) * rateVal : 0;

    row.getCell(1).value = inc.date;
    row.getCell(2).value = inc.session_label || "-";
    row.getCell(3).value = bitsVal;
    row.getCell(4).value = rateVal > 0 ? rateVal : "-";

    // Dynamic Formula: =IF(D{row}>0, (C{row}/{unitDivisor})*D{row}, 0)
    if (rateVal > 0) {
      row.getCell(5).value = {
        formula: `IF(D${incomeCurrentRow}>0, (C${incomeCurrentRow}/${unitDivisor})*D${incomeCurrentRow}, 0)`,
        result: expectedAmount,
      };
    } else {
      row.getCell(5).value = 0;
    }

    row.getCell(6).value = isSold ? "Sold" : "Unsold";
    row.getCell(7).value = inc.notes || "";
    if (hasMultiCurrencies) {
      row.getCell(8).value = inc.currency || currencyName;
      row.getCell(8).alignment = { horizontal: "center", vertical: "middle" };
    }

    // Formatting
    row.getCell(1).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(2).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(3).numFmt = "#,##0";
    row.getCell(3).alignment = { horizontal: "right", vertical: "middle" };
    row.getCell(4).numFmt = rateVal > 0 ? '"Rp "#,##0' : "@";
    row.getCell(4).alignment = { horizontal: "right", vertical: "middle" };
    row.getCell(5).numFmt = '"Rp "#,##0';
    row.getCell(5).alignment = { horizontal: "right", vertical: "middle" };
    row.getCell(6).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(7).alignment = { horizontal: "left", vertical: "middle" };

    row.eachCell({ includeEmpty: true }, (cell) => {
      cell.font = fontData;
      cell.border = borderThin;
      if (incomeCurrentRow % 2 === 0) {
        cell.fill = fillZebra;
      }
    });

    row.height = 20;
    incomeCurrentRow++;
  }

  // Prevent circular reference when table is empty: insert a placeholder data row
  if (sortedIncome.length === 0) {
    const row = sheetIncome.getRow(incomeCurrentRow);
    row.getCell(1).value = "-";
    row.getCell(2).value = "No income records";
    row.getCell(3).value = 0;
    row.getCell(4).value = "-";
    row.getCell(5).value = 0;
    row.getCell(6).value = "-";
    row.getCell(7).value = "";

    row.getCell(1).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(2).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(3).numFmt = "#,##0";
    row.getCell(3).alignment = { horizontal: "right", vertical: "middle" };
    row.getCell(4).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(5).numFmt = '"Rp "#,##0';
    row.getCell(5).alignment = { horizontal: "right", vertical: "middle" };
    row.getCell(6).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(7).alignment = { horizontal: "left", vertical: "middle" };

    row.eachCell({ includeEmpty: true }, (cell) => {
      cell.font = fontData;
      cell.border = borderThin;
    });

    row.height = 20;
    incomeCurrentRow++;
  }

  // Summary Row for Income
  const incomeTotalRowIndex = incomeCurrentRow;
  const incomeTotalRow = sheetIncome.getRow(incomeTotalRowIndex);
  incomeTotalRow.height = 24;
  incomeTotalRow.getCell(1).value = "";
  incomeTotalRow.getCell(2).value = "TOTAL REVENUE";
  incomeTotalRow.getCell(3).value = {
    formula: `SUM(C2:C${incomeTotalRowIndex - 1})`,
    result: summary.total_bits,
  };
  incomeTotalRow.getCell(4).value = "-";
  incomeTotalRow.getCell(5).value = {
    formula: `SUM(E2:E${incomeTotalRowIndex - 1})`,
    result: summary.total_income_idr,
  };
  incomeTotalRow.getCell(6).value = "";
  incomeTotalRow.getCell(7).value = "";

  incomeTotalRow.getCell(2).alignment = { horizontal: "left", vertical: "middle" };
  incomeTotalRow.getCell(3).numFmt = "#,##0";
  incomeTotalRow.getCell(3).alignment = { horizontal: "right", vertical: "middle" };
  incomeTotalRow.getCell(4).alignment = { horizontal: "center", vertical: "middle" };
  incomeTotalRow.getCell(5).numFmt = '"Rp "#,##0';
  incomeTotalRow.getCell(5).alignment = { horizontal: "right", vertical: "middle" };

  incomeTotalRow.eachCell({ includeEmpty: true }, (cell) => {
    cell.font = fontTotal;
    cell.fill = fillTotal;
    cell.border = borderTotal;
  });

  // =========================================================================
  // SHEET 3: Expenses
  // =========================================================================
  const sheetExpenses = workbook.addWorksheet("Expenses", {
    views: [{ state: "frozen", ySplit: 1 }],
  });

  sheetExpenses.columns = [
    { header: "Date", key: "date", width: 14 },
    { header: "Expense / Service", key: "label", width: 30 },
    { header: "Category / Notes", key: "notes", width: 34 },
    { header: "Amount (IDR)", key: "amount", width: 22 },
  ];

  const expensesHeaderRow = sheetExpenses.getRow(1);
  expensesHeaderRow.height = 26;
  expensesHeaderRow.eachCell((cell) => {
    cell.font = fontHeader;
    cell.fill = fillHeader;
    cell.alignment = { vertical: "middle", horizontal: "center" };
  });

  let expensesCurrentRow = 2;
  const sortedExpenses = [...expenses].sort(
    (a, b) => new Date(a.date).getTime() - new Date(b.date).getTime()
  );

  for (const exp of sortedExpenses) {
    const row = sheetExpenses.getRow(expensesCurrentRow);
    const amountVal = Number(exp.amount_idr) || 0;

    row.getCell(1).value = exp.date;
    row.getCell(2).value = exp.label;
    row.getCell(3).value = exp.notes || "-";
    row.getCell(4).value = amountVal;

    row.getCell(1).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(2).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(3).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(4).numFmt = '"Rp "#,##0';
    row.getCell(4).alignment = { horizontal: "right", vertical: "middle" };

    row.eachCell({ includeEmpty: true }, (cell) => {
      cell.font = fontData;
      cell.border = borderThin;
      if (expensesCurrentRow % 2 === 0) {
        cell.fill = fillZebra;
      }
    });

    row.height = 20;
    expensesCurrentRow++;
  }

  // Prevent circular reference when table is empty: insert a placeholder data row
  if (sortedExpenses.length === 0) {
    const row = sheetExpenses.getRow(expensesCurrentRow);
    row.getCell(1).value = "-";
    row.getCell(2).value = "No expenses recorded";
    row.getCell(3).value = "-";
    row.getCell(4).value = 0;

    row.getCell(1).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(2).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(3).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(4).numFmt = '"Rp "#,##0';
    row.getCell(4).alignment = { horizontal: "right", vertical: "middle" };

    row.eachCell({ includeEmpty: true }, (cell) => {
      cell.font = fontData;
      cell.border = borderThin;
    });

    row.height = 20;
    expensesCurrentRow++;
  }

  // Summary Row for Expenses
  const expensesTotalRowIndex = expensesCurrentRow;
  const expensesTotalRow = sheetExpenses.getRow(expensesTotalRowIndex);
  expensesTotalRow.height = 24;
  expensesTotalRow.getCell(1).value = "";
  expensesTotalRow.getCell(2).value = "TOTAL EXPENSES";
  expensesTotalRow.getCell(3).value = "";
  expensesTotalRow.getCell(4).value = {
    formula: `SUM(D2:D${expensesTotalRowIndex - 1})`,
    result: summary.total_expenses_idr,
  };

  expensesTotalRow.getCell(2).alignment = { horizontal: "left", vertical: "middle" };
  expensesTotalRow.getCell(4).numFmt = '"Rp "#,##0';
  expensesTotalRow.getCell(4).alignment = { horizontal: "right", vertical: "middle" };

  expensesTotalRow.eachCell({ includeEmpty: true }, (cell) => {
    cell.font = fontTotal;
    cell.fill = fillTotal;
    cell.border = borderTotal;
  });

  // =========================================================================
  // SHEET 4: Accounts & Bots
  // =========================================================================
  const sheetAccounts = workbook.addWorksheet("Accounts & Bots", {
    views: [{ state: "frozen", ySplit: 1 }],
  });

  const accountColumns = [
    { header: "Account / Bot", key: "name", width: 26 },
    { header: "Category", key: "category", width: 16 },
    { header: "Active Status", key: "status", width: 16 },
    { header: "Active Buffs", key: "buffs", width: 34 },
    { header: "Subscription License", key: "sub", width: 26 },
    { header: "Start Date", key: "start_date", width: 14 },
    { header: "End Date", key: "end_date", width: 14 },
    { header: "Renewal Cost (IDR)", key: "cost", width: 22 },
  ];
  if (hasFactions) {
    accountColumns.push({ header: "Race / Faction", key: "faction", width: 16 });
  }
  sheetAccounts.columns = accountColumns;

  const accountsHeaderRow = sheetAccounts.getRow(1);
  accountsHeaderRow.height = 26;
  accountsHeaderRow.eachCell((cell) => {
    cell.font = fontHeader;
    cell.fill = fillHeader;
    cell.alignment = { vertical: "middle", horizontal: "center" };
  });

  let accountsCurrentRow = 2;
  for (const acc of accounts) {
    const accKey = toRecordKey(acc.id, "account");
    const accBuffs = buffs.filter(
      (b) => toRecordKey(b.account_id, "account") === accKey
    );
    const accSub = subscriptions.find(
      (s) => toRecordKey(s.account_id, "account") === accKey
    );

    const row = sheetAccounts.getRow(accountsCurrentRow);
    const buffsSummary =
      accBuffs.length > 0
        ? accBuffs.map((b) => `${b.name} (${b.period || "timer"})`).join(", ")
        : "None";

    const costVal = accSub?.cost_idr ? Number(accSub.cost_idr) : 0;

    row.getCell(1).value = acc.name;
    row.getCell(2).value = (acc.category || "active").toUpperCase();
    row.getCell(3).value = acc.active ? "ONLINE" : "OFFLINE";
    row.getCell(4).value = buffsSummary;
    row.getCell(5).value = accSub ? accSub.name : "Free Tier";
    row.getCell(6).value = accSub?.start_date || "-";
    row.getCell(7).value = accSub?.end_date || "-";
    row.getCell(8).value = costVal;

    row.getCell(1).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(2).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(3).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(4).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(5).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(6).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(7).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(8).numFmt = '"Rp "#,##0';
    row.getCell(8).alignment = { horizontal: "right", vertical: "middle" };
    if (hasFactions) {
      row.getCell(9).value = acc.faction || "-";
      row.getCell(9).alignment = { horizontal: "center", vertical: "middle" };
    }

    row.eachCell({ includeEmpty: true }, (cell) => {
      cell.font = fontData;
      cell.border = borderThin;
      if (accountsCurrentRow % 2 === 0) {
        cell.fill = fillZebra;
      }
    });

    row.height = 20;
    accountsCurrentRow++;
  }

  // Prevent circular reference when table is empty: insert a placeholder data row
  if (accounts.length === 0) {
    const row = sheetAccounts.getRow(accountsCurrentRow);
    row.getCell(1).value = "No accounts registered";
    row.getCell(2).value = "-";
    row.getCell(3).value = "-";
    row.getCell(4).value = "None";
    row.getCell(5).value = "Free Tier";
    row.getCell(6).value = "-";
    row.getCell(7).value = "-";
    row.getCell(8).value = 0;

    row.getCell(1).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(2).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(3).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(4).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(5).alignment = { horizontal: "left", vertical: "middle" };
    row.getCell(6).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(7).alignment = { horizontal: "center", vertical: "middle" };
    row.getCell(8).numFmt = '"Rp "#,##0';
    row.getCell(8).alignment = { horizontal: "right", vertical: "middle" };
    if (hasFactions) {
      row.getCell(9).value = "-";
      row.getCell(9).alignment = { horizontal: "center", vertical: "middle" };
    }

    row.eachCell({ includeEmpty: true }, (cell) => {
      cell.font = fontData;
      cell.border = borderThin;
    });

    row.height = 20;
    accountsCurrentRow++;
  }

  // Summary Row for Accounts
  const accountsTotalRowIndex = accountsCurrentRow;
  const accountsTotalRow = sheetAccounts.getRow(accountsTotalRowIndex);
  accountsTotalRow.height = 24;
  accountsTotalRow.getCell(1).value = `TOTAL: ${accounts.length} ACCOUNTS`;
  accountsTotalRow.getCell(8).value = {
    formula: `SUM(H2:H${accountsTotalRowIndex - 1})`,
    result: subscriptions.reduce(
      (s, sub) => s + (sub.cost_idr || 0),
      0,
    ),
  };
  accountsTotalRow.getCell(1).alignment = { horizontal: "left", vertical: "middle" };
  accountsTotalRow.getCell(8).numFmt = '"Rp "#,##0';
  accountsTotalRow.getCell(8).alignment = { horizontal: "right", vertical: "middle" };

  accountsTotalRow.eachCell({ includeEmpty: true }, (cell) => {
    cell.font = fontTotal;
    cell.fill = fillTotal;
    cell.border = borderTotal;
  });

  // =========================================================================
  // SHEET 1: Populate Executive Summary
  // =========================================================================
  workbook.views = [
    {
      activeTab: 0,
      firstSheet: 0,
      x: 0,
      y: 0,
      width: 10000,
      height: 20000,
      visibility: "visible",
    },
  ];

  sheetSummary.columns = [
    { width: 4 },
    { width: 30 },
    { width: 24 },
    { width: 14 },
    { width: 40 },
  ];

  // Title Banner
  sheetSummary.mergeCells("B2:E2");
  const titleCell = sheetSummary.getCell("B2");
  titleCell.value = "SUPER FARM - EXECUTIVE FINANCIAL SUMMARY";
  titleCell.font = { name: "Segoe UI", size: 14, bold: true, color: { argb: "FFFFFFFF" } };
  titleCell.fill = {
    type: "pattern",
    pattern: "solid",
    fgColor: { argb: "FF0F172A" }, // Slate-900
  };
  titleCell.alignment = { vertical: "middle", horizontal: "center" };
  sheetSummary.getRow(2).height = 36;

  // Metadata block
  sheetSummary.getCell("B3").value = "Game Profile:";
  sheetSummary.getCell("C3").value = `${game.name} (${game.code})`;
  sheetSummary.getCell("B4").value = "Generated On:";
  sheetSummary.getCell("C4").value = new Date().toLocaleString();
  sheetSummary.getCell("B5").value = "Exported Engine:";
  sheetSummary.getCell("C5").value = "SurrealDB Local · Super Farm Client v1.2.1";

  ["B3", "B4", "B5"].forEach((addr) => {
    sheetSummary.getCell(addr).font = { name: "Segoe UI", size: 9, bold: true, color: { argb: "FF64748B" } };
  });
  ["C3", "C4", "C5"].forEach((addr) => {
    sheetSummary.getCell(addr).font = { name: "Segoe UI", size: 9, bold: false, color: { argb: "FF0F172A" } };
  });

  // Financial KPIs Header
  sheetSummary.getRow(7).height = 24;
  sheetSummary.getCell("B7").value = "FINANCIAL METRIC";
  sheetSummary.getCell("C7").value = "VALUE";
  sheetSummary.getCell("D7").value = "UNIT";
  sheetSummary.getCell("E7").value = "CALCULATION FORMULA & REFERENCE";

  ["B7", "C7", "D7", "E7"].forEach((addr) => {
    const c = sheetSummary.getCell(addr);
    c.font = fontHeader;
    c.fill = fillHeader;
    c.alignment = { vertical: "middle", horizontal: "center" };
    c.border = borderThin;
  });

  // Dynamic KPI Rows linked to Income and Expenses sheets!
  // Row 8: Currency Farmed
  sheetSummary.getCell("B8").value = `Total ${currencyName} Farmed`;
  sheetSummary.getCell("C8").value = {
    formula: `'Income & Sales'!C${incomeTotalRowIndex}`,
    result: summary.total_bits,
  };
  sheetSummary.getCell("D8").value = hasMultiCurrencies ? "Mixed" : currencyName;
  sheetSummary.getCell("E8").value = "='Income & Sales'!C" + incomeTotalRowIndex;

  // Row 9: Gross Income
  sheetSummary.getCell("B9").value = "Total Gross Income";
  sheetSummary.getCell("C9").value = {
    formula: `'Income & Sales'!E${incomeTotalRowIndex}`,
    result: summary.total_income_idr,
  };
  sheetSummary.getCell("D9").value = "IDR";
  sheetSummary.getCell("E9").value = "='Income & Sales'!E" + incomeTotalRowIndex;

  // Row 10: Total Expenses
  sheetSummary.getCell("B10").value = "Total Operating Expenses";
  sheetSummary.getCell("C10").value = {
    formula: `'Expenses'!D${expensesTotalRowIndex}`,
    result: summary.total_expenses_idr,
  };
  sheetSummary.getCell("D10").value = "IDR";
  sheetSummary.getCell("E10").value = "='Expenses'!D" + expensesTotalRowIndex;

  // Row 11: Net Profit (Live Dynamic Formula in Excel: =C9-C10)
  sheetSummary.getCell("B11").value = "Net Profit (Margin)";
  sheetSummary.getCell("C11").value = {
    formula: "C9-C10",
    result: summary.net_profit_idr,
  };
  sheetSummary.getCell("D11").value = "IDR";
  sheetSummary.getCell("E11").value = "= C9 (Gross Income) - C10 (Expenses)";

  // Row 12: Profit Margin %
  sheetSummary.getCell("B12").value = "Profit Margin %";
  sheetSummary.getCell("C12").value = {
    formula: "IF(C9>0, C11/C9, 0)",
    result:
      summary.total_income_idr > 0
        ? summary.net_profit_idr / summary.total_income_idr
        : 0,
  };
  sheetSummary.getCell("D12").value = "%";
  sheetSummary.getCell("E12").value = "= C11 (Net Profit) ÷ C9 (Gross Income)";

  for (let r = 8; r <= 12; r++) {
    sheetSummary.getRow(r).height = 22;
    sheetSummary.getCell(`B${r}`).alignment = { horizontal: "left", vertical: "middle" };
    sheetSummary.getCell(`C${r}`).alignment = { horizontal: "right", vertical: "middle" };
    sheetSummary.getCell(`D${r}`).alignment = { horizontal: "center", vertical: "middle" };
    sheetSummary.getCell(`E${r}`).alignment = { horizontal: "left", vertical: "middle" };

    if (r === 8) sheetSummary.getCell(`C${r}`).numFmt = "#,##0";
    else if (r === 12) sheetSummary.getCell(`C${r}`).numFmt = "0.0%";
    else sheetSummary.getCell(`C${r}`).numFmt = '"Rp "#,##0';

    ["B", "C", "D", "E"].forEach((col) => {
      const c = sheetSummary.getCell(`${col}${r}`);
      c.font = r === 11 ? fontTotal : fontData;
      c.border = r === 11 ? borderTotal : borderThin;
      if (r === 11) c.fill = fillTotal;
      else if (r % 2 === 0) c.fill = fillZebra;
    });
  }

  // Bot Status Summary
  sheetSummary.getRow(15).height = 24;
  sheetSummary.getCell("B15").value = "BOT CATEGORY";
  sheetSummary.getCell("C15").value = "COUNT";
  sheetSummary.getCell("D15").value = "SHARE";
  sheetSummary.getCell("E15").value = "DESCRIPTION";

  ["B15", "C15", "D15", "E15"].forEach((addr) => {
    const c = sheetSummary.getCell(addr);
    c.font = fontHeader;
    c.fill = fillHeader;
    c.alignment = { vertical: "middle", horizontal: "center" };
    c.border = borderThin;
  });

  const activeCount = accounts.filter(
    (a) => (a.category || "active") === "active"
  ).length;
  const stockCount = accounts.filter((a) => a.category === "stock").length;
  const bannedCount = accounts.filter((a) => a.category === "banned").length;

  const botLastRow = Math.max(2, accountsCurrentRow - 1);

  // Row 16: Active
  sheetSummary.getCell("B16").value = "Active Farming Bots";
  sheetSummary.getCell("C16").value = {
    formula: `COUNTIF('Accounts & Bots'!B2:B${botLastRow}, "ACTIVE")`,
    result: activeCount,
  };
  sheetSummary.getCell("D16").value = {
    formula: `IF(C19>0, C16/C19, 0)`,
    result: accounts.length > 0 ? activeCount / accounts.length : 0,
  };
  sheetSummary.getCell("E16").value = "Bots currently online and generating Bits";

  // Row 17: Stock
  sheetSummary.getCell("B17").value = "Stock / Mule Bots";
  sheetSummary.getCell("C17").value = {
    formula: `COUNTIF('Accounts & Bots'!B2:B${botLastRow}, "STOCK")`,
    result: stockCount,
  };
  sheetSummary.getCell("D17").value = {
    formula: `IF(C19>0, C17/C19, 0)`,
    result: accounts.length > 0 ? stockCount / accounts.length : 0,
  };
  sheetSummary.getCell("E17").value = "Reserve mule accounts for inventory & trade";

  // Row 18: Banned
  sheetSummary.getCell("B18").value = "Banned / Restricted Bots";
  sheetSummary.getCell("C18").value = {
    formula: `COUNTIF('Accounts & Bots'!B2:B${botLastRow}, "BANNED")`,
    result: bannedCount,
  };
  sheetSummary.getCell("D18").value = {
    formula: `IF(C19>0, C18/C19, 0)`,
    result: accounts.length > 0 ? bannedCount / accounts.length : 0,
  };
  sheetSummary.getCell("E18").value = "Restricted accounts under penalty";

  // Row 19: Total
  sheetSummary.getCell("B19").value = "Total Registered Bots";
  sheetSummary.getCell("C19").value = {
    formula: `SUM(C16:C18)`,
    result: accounts.length,
  };
  sheetSummary.getCell("D19").value = "100.0%";
  sheetSummary.getCell("E19").value = "= Total accounts registered in database";

  for (let r = 16; r <= 19; r++) {
    sheetSummary.getRow(r).height = 20;
    sheetSummary.getCell(`B${r}`).alignment = { horizontal: "left", vertical: "middle" };
    sheetSummary.getCell(`C${r}`).alignment = { horizontal: "right", vertical: "middle" };
    sheetSummary.getCell(`C${r}`).numFmt = "#,##0";
    sheetSummary.getCell(`D${r}`).alignment = { horizontal: "center", vertical: "middle" };
    sheetSummary.getCell(`D${r}`).numFmt = "0.0%";
    sheetSummary.getCell(`E${r}`).alignment = { horizontal: "left", vertical: "middle" };

    ["B", "C", "D", "E"].forEach((col) => {
      const c = sheetSummary.getCell(`${col}${r}`);
      c.font = r === 19 ? fontTotal : fontData;
      c.border = r === 19 ? borderTotal : borderThin;
      if (r === 19) c.fill = fillTotal;
      else if (r % 2 === 0) c.fill = fillZebra;
    });
  }

  return workbook;
}

export async function exportDashboardToExcel(
  params: ExportExcelParams,
): Promise<string | null> {
  const workbook = await buildExcelWorkbook(params);

  const timestamp = new Date().toISOString().slice(0, 10);
  const cleanGameCode = (
    params.game.code ||
    params.game.id ||
    "Farm"
  ).replace(/[^a-zA-Z0-9]/g, "_");
  const cleanProfileSlug = (params.profileName || "")
    .trim()
    .replace(/[^a-zA-Z0-9_-]+/g, "_")
    .replace(/^_+|_+$/g, "");
  const fileName = cleanProfileSlug
    ? `SuperFarm_${cleanProfileSlug}_${cleanGameCode}_${timestamp}.xlsx`
    : `SuperFarm_${cleanGameCode}_${timestamp}.xlsx`;

  // If running outside browser environment, return early
  if (typeof window === "undefined" || typeof document === "undefined") {
    return fileName;
  }

  // Generate binary buffer & create blob
  const buffer = await workbook.xlsx.writeBuffer();
  const blob = new Blob([buffer], {
    type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
  });

  // 1. Pop native File Explorer Save Dialog if supported (Chromium / WebView2)
  if ("showSaveFilePicker" in window) {
    try {
      const handle = await (window as any).showSaveFilePicker({
        suggestedName: fileName,
        types: [
          {
            description: "Excel Workbook (*.xlsx)",
            accept: {
              "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet": [
                ".xlsx",
              ],
            },
          },
        ],
      });

      const writable = await handle.createWritable();
      await writable.write(blob);
      await writable.close();

      return handle.name || fileName;
    } catch (err: any) {
      // AbortError is thrown when user clicks Cancel or closes the dialog
      if (err?.name === "AbortError") {
        return null;
      }
      console.warn("showSaveFilePicker failed or was blocked; falling back to direct download:", err);
    }
  }

  // 2. Fallback for environments where showSaveFilePicker is unavailable
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = fileName;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(link.href);

  return fileName;
}
