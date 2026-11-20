/**
 * Reactive Theme Management (macOS Light / Dark Mode)
 * Persists user preference to localStorage and updates documentElement.classList
 */

class ThemeManager {
  isDark = $state(false);

  init() {
    if (typeof window === "undefined") return;
    const stored = localStorage.getItem("theme");
    const prefersDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
    this.isDark = stored === "dark" || (!stored && prefersDark);
    this.apply();
  }

  toggle() {
    this.isDark = !this.isDark;
    this.apply();
  }

  private apply() {
    if (typeof document === "undefined") return;
    if (this.isDark) {
      document.documentElement.classList.add("dark");
      localStorage.setItem("theme", "dark");
    } else {
      document.documentElement.classList.remove("dark");
      localStorage.setItem("theme", "light");
    }
  }
}

export const theme = new ThemeManager();
