/**
 * Reactive UI Scale Management for Super Farm
 * Supports custom zoom levels from 75% up to 200%.
 * Persists user preference to localStorage and updates documentElement zoom.
 */

export const SCALE_PRESETS = [75, 85, 100, 110, 125, 150, 175, 200] as const;

class ScaleManager {
  scale = $state<number>(100);
  private initialized = false;

  init() {
    if (typeof window === "undefined" || this.initialized) return;
    this.initialized = true;

    const stored = localStorage.getItem("ui-scale");
    if (stored) {
      const parsed = parseInt(stored, 10);
      if (!isNaN(parsed) && parsed >= 75 && parsed <= 200) {
        this.scale = parsed;
      }
    }
    this.apply();
    this.bindKeyboardShortcuts();
  }

  setScale(newScale: number) {
    this.scale = Math.min(200, Math.max(75, Math.round(newScale)));
    this.apply();
  }

  zoomIn() {
    const nextPreset = SCALE_PRESETS.find((s) => s > this.scale);
    if (nextPreset !== undefined) {
      this.setScale(nextPreset);
    } else {
      this.setScale(this.scale + 10);
    }
  }

  zoomOut() {
    const prevPreset = [...SCALE_PRESETS].reverse().find((s) => s < this.scale);
    if (prevPreset !== undefined) {
      this.setScale(prevPreset);
    } else {
      this.setScale(this.scale - 10);
    }
  }

  reset() {
    this.setScale(100);
  }

  private apply() {
    if (typeof document === "undefined") return;
    (document.documentElement.style as any).zoom = `${this.scale}%`;
    localStorage.setItem("ui-scale", String(this.scale));
  }

  private bindKeyboardShortcuts() {
    window.addEventListener("keydown", (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey) {
        if (e.key === "=" || e.key === "+") {
          e.preventDefault();
          this.zoomIn();
        } else if (e.key === "-" || e.key === "_") {
          e.preventDefault();
          this.zoomOut();
        } else if (e.key === "0") {
          e.preventDefault();
          this.reset();
        }
      }
    });
  }
}

export const scale = new ScaleManager();
