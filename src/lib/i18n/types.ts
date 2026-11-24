/**
 * Localization Type Definitions for Super Farm
 */
export interface Translations {
  // Common
  'common.cancel': string;
  'common.confirm': string;
  'common.delete': string;
  'common.manage': string;
  'common.close': string;
  'common.retry': string;
  'common.filter': string;
  'common.searchPlaceholder': string;
  'common.optional': string;
  'common.ok': string;
  'common.confirmAction': string;
  'common.proceedConfirm': string;

  // TopBar
  'topbar.versionTooltip': string;
  'topbar.selectGame': string;
  'topbar.addGame': string;
  'topbar.dbStatus': string;
  'topbar.dbTooltipTitle': string;
  'topbar.dbTooltipDesc': string;
  'topbar.themeToDark': string;
  'topbar.themeToLight': string;
  'topbar.languageTooltip': string;
  'topbar.refreshTooltip': string;
  'topbar.scaleTooltip': string;
  'topbar.comingSoonBadge': string;
  'topbar.comingSoonTitle': string;
  'topbar.comingSoonDesc': string;

  // KPI
  'kpi.bitsFarmed': string;
  'kpi.bitsFarmedTooltip': string;
  'kpi.soldPill': string;
  'kpi.unsoldPill': string;
  'kpi.unsoldEstimateTooltip': string;
  'kpi.rate': string;
  'kpi.rateTooltip': string;
  'kpi.totalIncome': string;
  'kpi.totalIncomeTooltip': string;
  'kpi.salesCount': string;
  'kpi.totalExpenses': string;
  'kpi.totalExpensesTooltip': string;
  'kpi.expensesCount': string;
  'kpi.netProfit': string;
  'kpi.netProfitTooltip': string;
  'kpi.netProfitSub': string;

  // Tabs & Toolbar
  'tabs.income': string;
  'tabs.expenses': string;
  'tabs.accounts': string;
  'toolbar.exportExcel': string;
  'toolbar.exporting': string;
  'toolbar.exportTooltip': string;
  'toolbar.addEntry': string;
  'toolbar.failedLoad': string;

  // Categories
  'category.active': string;
  'category.activeDesc': string;
  'category.stock': string;
  'category.stockDesc': string;
  'category.banned': string;
  'category.bannedDesc': string;

  // Accounts Table
  'accounts.empty': string;
  'accounts.filterAll': string;
  'accounts.filterActive': string;
  'accounts.filterStock': string;
  'accounts.filterBanned': string;
  'accounts.showingBots': string;
  'accounts.thAccount': string;
  'accounts.thCategory': string;
  'accounts.thBuffs': string;
  'accounts.thSubscription': string;
  'accounts.thActions': string;
  'accounts.noNotes': string;
  'accounts.noBuffs': string;
  'accounts.buffExpires': string;
  'accounts.buffCost': string;
  'accounts.subTitle': string;
  'accounts.subStartRenews': string;
  'accounts.subFee': string;
  'accounts.freeTier': string;
  'accounts.storageMule': string;
  'accounts.subRenews': string;
  'accounts.manageTooltip': string;
  'accounts.deleteTooltip': string;
  'accounts.footerSummary': string;
  'accounts.footerSync': string;

  // Income Table
  'income.empty': string;
  'income.filterAll': string;
  'income.filterSold': string;
  'income.filterUnsold': string;
  'income.quickSellTooltip': string;
  'income.soldCount': string;
  'income.unsoldCount': string;
  'income.footerSummary': string;
  'income.thDate': string;
  'income.thSession': string;
  'income.thBits': string;
  'income.thRate': string;
  'income.thAmount': string;
  'income.thActions': string;
  'income.unsold': string;
  'income.unsoldTooltip': string;
  'income.editTooltip': string;
  'income.deleteTooltip': string;
  'income.showing': string;
  'income.total': string;

  // Expenses Table
  'expenses.empty': string;
  'expenses.thDate': string;
  'expenses.thService': string;
  'expenses.thCategory': string;
  'expenses.thAmount': string;
  'expenses.thActions': string;
  'expenses.editTooltip': string;
  'expenses.deleteTooltip': string;
  'expenses.showing': string;
  'expenses.total': string;

  // Pagination
  'pagination.showing': string;
  'pagination.pageOf': string;
  'pagination.rowsPerPage': string;
  'pagination.first': string;
  'pagination.previous': string;
  'pagination.next': string;
  'pagination.last': string;

  // Add / Edit Entry Dialog
  'dialog.logIncome': string;
  'dialog.editIncome': string;
  'dialog.logExpense': string;
  'dialog.editExpense': string;
  'dialog.addAccount': string;
  'dialog.logIncomeDesc': string;
  'dialog.editIncomeDesc': string;
  'dialog.logExpenseDesc': string;
  'dialog.editExpenseDesc': string;
  'dialog.addAccountDesc': string;
  'dialog.bitsMillions': string;
  'dialog.ratePerMillion': string;
  'dialog.ratePlaceholder': string;
  'dialog.estimatedValue': string;
  'dialog.date': string;
  'dialog.sessionLabel': string;
  'dialog.sessionPlaceholder': string;
  'dialog.notesOptional': string;
  'dialog.notesPlaceholder': string;
  'dialog.saveIncome': string;
  'dialog.updateIncome': string;
  'dialog.expenseLabel': string;
  'dialog.expensePlaceholder': string;
  'dialog.amountIdr': string;
  'dialog.expenseNotesPlaceholder': string;
  'dialog.saveExpense': string;
  'dialog.updateExpense': string;
  'dialog.accountName': string;
  'dialog.accountNamePlaceholder': string;
  'dialog.category': string;
  'dialog.accountNotes': string;
  'dialog.accountNotesPlaceholder': string;
  'dialog.saveAccount': string;

  // Account Operations Dialog
  'operations.title': string;
  'operations.category': string;
  'operations.description': string;
  'operations.tabBuffs': string;
  'operations.tabSubscription': string;
  'operations.applyNewBuff': string;
  'operations.modifyBuff': string;
  'operations.cancelEdit': string;
  'operations.buffName': string;
  'operations.buffNamePlaceholder': string;
  'operations.duration': string;
  'operations.weekly': string;
  'operations.monthly': string;
  'operations.customDate': string;
  'operations.applyBuff': string;
  'operations.updateBuff': string;
  'operations.activeBuffsHeading': string;
  'operations.totalBuffs': string;
  'operations.noActiveBuffs': string;
  'operations.cost': string;
  'operations.editBuffTooltip': string;
  'operations.removeBuffTooltip': string;
  'operations.licenseStatus': string;
  'operations.unlicensedStatus': string;
  'operations.removeSubTooltip': string;
  'operations.subName': string;
  'operations.subNamePlaceholder': string;
  'operations.startDate': string;
  'operations.endDate': string;
  'operations.saveSub': string;
  'operations.unlicensed': string;

  // Period Filter
  'filter.period': string;
  'filter.all': string;
  'filter.daily': string;
  'filter.weekly': string;
  'filter.monthly': string;
  'filter.custom': string;
  'filter.today': string;
  'filter.thisWeek': string;
  'filter.thisMonth': string;
  'filter.prevDay': string;
  'filter.nextDay': string;
  'filter.prevWeek': string;
  'filter.nextWeek': string;
  'filter.prevMonth': string;
  'filter.nextMonth': string;
  'filter.pickDate': string;
  'filter.startDate': string;
  'filter.endDate': string;
  'filter.reset': string;
  'filter.activePeriod': string;
  'filter.matchingCount': string;
  'filter.allDataBadge': string;
  'filter.customRangeDesc': string;

  // DatePicker
  'datePicker.selectDate': string;
  'datePicker.clear': string;
  'datePicker.today': string;

  // Confirmations & Alerts
  'confirm.deleteIncomeTitle': string;
  'confirm.deleteIncomeDesc': string;
  'confirm.deleteIncomeBtn': string;
  'confirm.deleteExpenseTitle': string;
  'confirm.deleteExpenseDesc': string;
  'confirm.deleteExpenseBtn': string;
  'confirm.deleteAccountTitle': string;
  'confirm.deleteAccountDesc': string;
  'confirm.deleteAccountBtn': string;
  'confirm.deleteBuffTitle': string;
  'confirm.deleteBuffDesc': string;
  'confirm.deleteBuffBtn': string;
  'confirm.deleteSubTitle': string;
  'confirm.deleteSubDesc': string;
  'confirm.deleteSubBtn': string;
  'alert.expiryRequiredTitle': string;
  'alert.expiryRequiredDesc': string;
  'alert.exportCompleteTitle': string;
  'alert.exportCompleteDesc': string;
  'alert.exportFailedTitle': string;
  'alert.createIncomeError': string;
  'alert.updateIncomeError': string;
  'alert.deleteIncomeError': string;
  'alert.createExpenseError': string;
  'alert.updateExpenseError': string;
  'alert.deleteExpenseError': string;
  'alert.createAccountError': string;
  'alert.updateCategoryError': string;
  'alert.deleteAccountError': string;
  'alert.createBuffError': string;
  'alert.updateBuffError': string;
  'alert.deleteBuffError': string;
  'alert.createSubError': string;
  'alert.deleteSubError': string;
}

export type TranslationKey = keyof Translations;
export type Locale = 'id' | 'en';
