import { idTranslations } from './id.ts';
import { enTranslations } from './en.ts';
import type { TranslationKey, Locale } from './types.ts';

/**
 * Reactive Internationalization Manager for Super Farm
 * Defaults to 'id' (Bahasa Indonesia).
 * Automatically persists user choice in localStorage ('app_locale').
 */
class I18nManager {
  current = $state<Locale>('id');

  init() {
    if (typeof window === 'undefined') return;
    try {
      const stored = localStorage.getItem('app_locale') as Locale | null;
      if (stored === 'id' || stored === 'en') {
        this.current = stored;
      } else {
        this.current = 'id';
      }
    } catch {
      this.current = 'id';
    }
  }

  setLocale(locale: Locale) {
    this.current = locale;
    if (typeof window !== 'undefined') {
      try {
        localStorage.setItem('app_locale', locale);
      } catch (e) {
        console.warn('Failed to persist locale to localStorage:', e);
      }
    }
  }

  toggleLocale() {
    this.setLocale(this.current === 'id' ? 'en' : 'id');
  }

  t(key: TranslationKey, params?: Record<string, string | number>): string {
    const dict = this.current === 'id' ? idTranslations : enTranslations;
    let text: string = dict[key] || idTranslations[key] || key;
    if (params) {
      for (const [k, v] of Object.entries(params)) {
        text = text.replace(new RegExp(`\\{${k}\\}`, 'g'), String(v));
      }
    }
    return text;
  }
}

export const i18n = new I18nManager();
export const t = (key: TranslationKey, params?: Record<string, string | number>) =>
  i18n.t(key, params);
export type { Locale, TranslationKey };
