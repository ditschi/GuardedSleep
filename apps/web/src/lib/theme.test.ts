import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  applyTheme,
  isThemeSetting,
  resolveTheme,
  schemeFor,
  THEME_COLOR,
  NIGHT_THEME_COLOR,
  readThemeSetting,
  storeThemeSetting,
  THEME_STORAGE_KEY,
  type ThemeSetting,
} from "./theme";

import { NIGHT_STORAGE_KEY, nightActive, type NightSettings } from "./night-mode";
import { localMoment, timeOfDay, type MinuteOfDay } from "./night-window";
import bootScript from "../../public/theme-boot.js?raw";

describe("resolveTheme", () => {
  it("honours an explicit setting", () => {
    expect(resolveTheme("dark", false)).toBe("dark");
    expect(resolveTheme("light", true)).toBe("light");
  });

  it("follows the system for system", () => {
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
  });

  it("dims on the monitoring baby device regardless of the setting", () => {
    for (const s of ["dark", "light", "system"] as const) {
      expect(resolveTheme(s, false, true)).toBe("dim");
    }
  });

  it("validates stored values", () => {
    expect(isThemeSetting("system")).toBe(true);
    expect(isThemeSetting("dim")).toBe(false);
    expect(isThemeSetting(null)).toBe(false);
  });
});

describe("applyTheme", () => {
  it("sets data-theme and the browser chrome colour", () => {
    document.head.innerHTML = '<meta name="theme-color" content="#000000" />';
    applyTheme(document, "light");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(document.documentElement.dataset.scheme).toBe("day");
    expect(document.querySelector('meta[name="theme-color"]')).toHaveAttribute(
      "content",
      THEME_COLOR.light,
    );
  });
});

/** Runs public/theme-boot.js against the current document, as the browser does before paint. */
function runBoot(): void {
  new Function(bootScript)();
}

describe("theme-boot.js agrees with resolveTheme", () => {
  afterEach(() => {
    window.localStorage.clear();
    delete document.documentElement.dataset.theme;
    vi.restoreAllMocks();
  });

  function bootWith(stored: string | null, prefersLight: boolean): string | undefined {
    document.head.innerHTML = '<meta name="theme-color" content="#000000" />';
    if (stored === null) window.localStorage.removeItem(THEME_STORAGE_KEY);
    else window.localStorage.setItem(THEME_STORAGE_KEY, stored);
    vi.spyOn(window, "matchMedia").mockImplementation(
      (query) => ({ matches: prefersLight && query.includes("light") }) as MediaQueryList,
    );
    runBoot();
    return document.documentElement.dataset.theme;
  }

  it("defaults to dark and the Dusk scheme without a stored setting", () => {
    expect(bootWith(null, true)).toBe("dark");
    expect(document.documentElement.dataset.scheme).toBe("dusk");
    expect(resolveTheme("dark", true)).toBe("dark");
  });

  it.each<[ThemeSetting, boolean]>([
    ["dark", true],
    ["dark", false],
    ["light", true],
    ["light", false],
    ["system", true],
    ["system", false],
  ])("setting %s, system prefers light: %s", (setting, prefersLight) => {
    const applied = resolveTheme(setting, !prefersLight);
    expect(bootWith(setting, prefersLight)).toBe(applied);
    expect(document.documentElement.dataset.scheme).toBe(schemeFor(applied));
  });

  it("ignores garbage and keeps the dark default", () => {
    expect(bootWith("neon", false)).toBe("dark");
  });

  it("paints the browser chrome like applyTheme", () => {
    bootWith("light", false);
    expect(document.querySelector('meta[name="theme-color"]')).toHaveAttribute(
      "content",
      THEME_COLOR.light,
    );
  });

  it("falls back to dark when storage throws", () => {
    document.head.innerHTML = "";
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    runBoot();
    expect(document.documentElement.dataset.theme).toBe("dark");
  });
});

describe("schemeFor", () => {
  it("uses Dusk by default and Day for a light theme", () => {
    expect(schemeFor("dark")).toBe("dusk");
    expect(schemeFor("light")).toBe("day");
    expect(schemeFor("dim")).toBe("dusk");
  });

  it("is Ember in night mode on top of every theme", () => {
    for (const theme of ["dark", "light", "dim"] as const) {
      expect(schemeFor(theme, true)).toBe("ember");
    }
  });

  it("applyTheme sets Ember and a black browser chrome for night mode", () => {
    document.head.innerHTML = '<meta name="theme-color" content="#ffffff" />';
    applyTheme(document, "light", true);
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(document.documentElement.dataset.scheme).toBe("ember");
    expect(document.querySelector('meta[name="theme-color"]')).toHaveAttribute(
      "content",
      NIGHT_THEME_COLOR,
    );
  });
});

describe("theme-boot.js agrees with nightActive", () => {
  afterEach(() => {
    window.localStorage.clear();
    delete document.documentElement.dataset.theme;
    delete document.documentElement.dataset.scheme;
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  function bootNight(stored: unknown, themeStored: string | null = null): string | undefined {
    document.head.innerHTML = '<meta name="theme-color" content="#000000" />';
    window.localStorage.removeItem(THEME_STORAGE_KEY);
    if (themeStored !== null) window.localStorage.setItem(THEME_STORAGE_KEY, themeStored);
    if (stored === null) window.localStorage.removeItem(NIGHT_STORAGE_KEY);
    else window.localStorage.setItem(NIGHT_STORAGE_KEY, JSON.stringify(stored));
    runBoot();
    return document.documentElement.dataset.scheme;
  }

  it("paints Ember before the first frame when night mode is on", () => {
    expect(bootNight({ mode: "on", from: 1260, to: 420 })).toBe("ember");
    expect(document.querySelector('meta[name="theme-color"]')).toHaveAttribute(
      "content",
      NIGHT_THEME_COLOR,
    );
    // Over the Day theme as well.
    expect(bootNight({ mode: "on", from: 1260, to: 420 }, "light")).toBe("ember");
  });

  it("keeps Dusk or Day when off, absent or unreadable", () => {
    expect(bootNight({ mode: "off", from: 1260, to: 420 })).toBe("dusk");
    expect(bootNight(null, "light")).toBe("day");
    window.localStorage.removeItem(THEME_STORAGE_KEY);
    window.localStorage.setItem(NIGHT_STORAGE_KEY, "{broken");
    runBoot();
    expect(document.documentElement.dataset.scheme).toBe("dusk");
  });

  // The same table runs through night-mode.ts: both must give one answer at every instant.
  const MIN = 60_000;
  const table: ReadonlyArray<[string, NightSettings, number]> = [
    ["wrapped window, 23:00", auto(), 23 * 60],
    ["wrapped window, 03:00", auto(), 3 * 60],
    ["wrapped window, 07:00", auto(), 7 * 60],
    ["wrapped window, noon", auto(), 12 * 60],
    ["day window inside", auto({ from: 13 * 60, to: 15 * 60 }), 14 * 60],
    ["day window outside", auto({ from: 13 * 60, to: 15 * 60 }), 16 * 60],
    ["empty window", auto({ from: 600, to: 600 }), 600],
  ];

  function atMinute(minutes: number): MinuteOfDay {
    return timeOfDay(Math.floor(minutes / 60), minutes % 60);
  }

  function auto(over: { from?: number; to?: number } = {}): NightSettings {
    return {
      nightMode: "auto",
      nightFromMinute: atMinute(over.from ?? 21 * 60),
      nightToMinute: atMinute(over.to ?? 7 * 60),
    };
  }

  it.each(table)("%s", (_name, s, minuteOfDay) => {
    // Local midnight of the test zone plus the minute: the script reads the zone as `Date` does.
    const local = new Date(2026, 9, 20, 0, minuteOfDay, 0).getTime();
    vi.useFakeTimers();
    vi.setSystemTime(local);
    const expected = nightActive(s, localMoment(local));
    const scheme = bootNight({
      mode: s.nightMode,
      from: s.nightFromMinute,
      to: s.nightToMinute,
    });
    expect(scheme === "ember", `${_name} at ${minuteOfDay * MIN}`).toBe(expected);
  });

  it("ignores an override stored by an older version", () => {
    vi.useFakeTimers();
    const now = new Date(2026, 9, 20, 23, 0, 0).getTime();
    vi.setSystemTime(now);
    const held = { active: false, until: now + 8 * 60 * MIN };
    expect(bootNight({ mode: "auto", from: 1260, to: 420, override: held })).toBe("ember");
  });
});

// Read from disk: Vitest does not hand back CSS sources through `?raw`.
const themeCss = readFileSync(resolve(process.cwd(), "src/lib/ui/theme.css"), "utf8");

/** The custom properties a CSS rule with this exact selector sets. */
function tokens(selector: string): Map<string, string> {
  const out = new Map<string, string>();
  const css = themeCss.replace(/\/\*[\s\S]*?\*\//g, "");
  const rules = css.matchAll(/([^{}]+)\{([^{}]*)\}/g);
  for (const [, sel = "", body = ""] of rules) {
    if (!sel.split(",").some((part) => part.trim() === selector)) continue;
    for (const [, name = "", value = ""] of body.matchAll(/(--[\w-]+):\s*([^;]+);/g)) {
      out.set(name, value.trim());
    }
  }
  return out;
}

function luminance(hex: string): number {
  const channel = (i: number): number => {
    const c = parseInt(hex.slice(1 + i * 2, 3 + i * 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2);
}

function contrast(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

describe("colour scheme tokens", () => {
  const schemes = ["dusk", "day", "ember"] as const;

  it.each(schemes)("%s: body text reaches 4.5:1 on its surfaces", (scheme) => {
    const t = tokens(`:root[data-scheme="${scheme}"]`);
    for (const surface of ["--gs-bg", "--gs-surface", "--gs-surface-variant"]) {
      for (const text of ["--gs-on-bg", "--gs-on-surface-variant"]) {
        expect(contrast(t.get(text)!, t.get(surface)!), `${text} on ${surface}`).toBeGreaterThan(
          4.5,
        );
      }
    }
    expect(contrast(t.get("--gs-on-primary")!, t.get("--gs-primary")!)).toBeGreaterThan(4.5);
    expect(
      contrast(t.get("--gs-on-primary-container")!, t.get("--gs-primary-container")!),
    ).toBeGreaterThan(4.5);
    expect(contrast(t.get("--gs-primary")!, t.get("--gs-surface")!)).toBeGreaterThan(4.5);
  });

  it.each(schemes)("%s: monitor text reaches 7:1", (scheme) => {
    const t = tokens(`:root[data-scheme="${scheme}"]`);
    for (const surface of ["--gs-bg", "--gs-surface", "--gs-surface-variant"]) {
      expect(contrast(t.get("--gs-on-bg")!, t.get(surface)!), surface).toBeGreaterThanOrEqual(7);
    }
  });

  it("Dusk is also the :root default", () => {
    expect(tokens(":root").get("--gs-bg")).toBe(tokens(':root[data-scheme="dusk"]').get("--gs-bg"));
  });

  it("no scheme or theme overrides a safety token", () => {
    for (const scheme of schemes) {
      const names = [...tokens(`:root[data-scheme="${scheme}"]`).keys()];
      expect(names.filter((n) => n.startsWith("--safety-"))).toEqual([]);
    }
    const dim = [...tokens(':root[data-theme="dim"]').keys()];
    expect(dim.filter((n) => n.startsWith("--safety-"))).toEqual([]);
  });

  it("the safety set defines every role and the four alert palettes", () => {
    const names = new Set([...tokens(":root").keys()].filter((n) => n.startsWith("--safety-")));
    for (const role of ["info", "warn", "alert", "caution", "ok"]) {
      expect(names.has(`--safety-${role}`), role).toBe(true);
    }
    for (const palette of ["noise", "lost", "alarm", "battery"]) {
      for (const part of ["bg", "surface", "on", "accent", "slab", "on-slab", "slab-border"]) {
        expect(names.has(`--safety-${palette}-${part}`), `${palette}-${part}`).toBe(true);
      }
    }
  });

  it("alert slab text reaches 7:1", () => {
    const t = tokens(":root");
    for (const palette of ["noise", "lost", "alarm", "battery"]) {
      expect(
        contrast(t.get(`--safety-${palette}-on-slab`)!, t.get(`--safety-${palette}-slab`)!),
        palette,
      ).toBeGreaterThanOrEqual(7);
    }
    expect(contrast(t.get("--safety-on-info")!, t.get("--safety-info")!)).toBeGreaterThanOrEqual(7);
  });
});

const SAFETY_HUES = { info: 213, warning: 25, alert: 5, caution: 45, ok: 146 } as const;

/** Status colours in a scheme block are safety colours, not scheme colours. */
const STATUS_TOKENS = new Set(["--gs-ok", "--gs-warn", "--gs-bad", "--gs-error", "--gs-on-error"]);

/** "token: safety name" for every colour within 20 degrees of a safety hue; greys have no hue. */
function nearSafetyHue(colours: ReadonlyMap<string, string>): string[] {
  return [...colours].flatMap(([name, hex]) => {
    if (STATUS_TOKENS.has(name) || !/^#[0-9a-f]{6}$/i.test(hex)) return [];
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as [
      number,
      number,
      number,
    ];
    const max = Math.max(r, g, b);
    const chroma = max - Math.min(r, g, b);
    if (chroma < 4) return [];
    const sector =
      max === r ? (g - b) / chroma : max === g ? 2 + (b - r) / chroma : 4 + (r - g) / chroma;
    const hue = (sector * 60 + 360) % 360;
    return Object.entries(SAFETY_HUES)
      .filter(([, safety]) => Math.abs(((hue - safety + 540) % 360) - 180) < 20)
      .map(([safety]) => `${name}: ${safety}`);
  });
}

describe("Horizont tokens", () => {
  // spec: ui-appearance/dusk-tokens
  it("Dusk uses the Horizont tokens within the contrast floors", () => {
    const dusk = tokens(':root[data-scheme="dusk"]');
    expect(dusk.get("--gs-bg")).toBe("#0d0b16");
    expect(dusk.get("--gs-on-bg")).toBe("#edeaf6");
    expect(dusk.get("--gs-primary")).toBe("#b7a6f5");
    for (const scheme of ["dusk", "day"]) {
      const t = tokens(`:root[data-scheme="${scheme}"]`);
      for (const surface of [
        "bg",
        "surface",
        "surface-low",
        "surface-variant",
        "surface-highest",
      ]) {
        const on = t.get(`--gs-${surface}`)!;
        expect(contrast(t.get("--gs-on-bg")!, on), surface).toBeGreaterThanOrEqual(7);
        expect(contrast(t.get("--gs-on-surface-variant")!, on), surface).toBeGreaterThanOrEqual(
          4.5,
        );
      }
    }
  });

  // spec: ui-appearance/horizont-hues-keep-away-from-safety-hues
  it.each(["dusk", "day"])("%s: no scheme colour lies within 20 degrees of a safety hue", (s) => {
    expect(nearSafetyHue(tokens(`:root[data-scheme="${s}"]`))).toEqual([]);
  });

  // spec: ui-appearance/a-scheme-colour-near-info-blue-failure
  it("a scheme colour near info blue fails the check", () => {
    // Hue 200 degrees, 13 from info (213).
    const colours = new Map([...tokens(':root[data-scheme="dusk"]'), ["--gs-added", "#0088cc"]]);
    expect(nearSafetyHue(colours)).toEqual(["--gs-added: info"]);
  });
});

/*
 * Cross-check of theme.css against the Compose theme (Theme.kt): the two hand-written token files
 * must carry the same colours. This test goes away once `add-quality-gates` generates both files
 * from tokens.json.
 */
const themeKt = readFileSync(
  resolve(process.cwd(), "../android/app/src/main/kotlin/org/guardedsleep/app/ui/theme/Theme.kt"),
  "utf8",
);

/** `name = Color(0xFFRRGGBB)` pairs of the Kotlin `val <block> =` declaration, as lowercase #rrggbb. */
function kotlinColors(block: string): Map<string, string> {
  const start = themeKt.indexOf(`val ${block} =`);
  if (start < 0) throw new Error(`Theme.kt has no val ${block}`);
  const end = themeKt.indexOf("\n    )\n", start);
  const out = new Map<string, string>();
  for (const [, name = "", hex = ""] of themeKt
    .slice(start, end)
    .matchAll(/(\w+) = Color\(0xFF([0-9A-Fa-f]{6})\)/g)) {
    out.set(name, `#${hex.toLowerCase()}`);
  }
  return out;
}

describe("theme.css matches Theme.kt", () => {
  const pairs = [
    ["dusk", "DuskScheme", "DuskApp"],
    ["day", "DayScheme", "DayApp"],
    ["ember", "EmberScheme", "EmberApp"],
  ] as const;
  // Tokens whose CSS name is not the Compose role name in kebab case.
  const renamed = {
    bg: "background",
    surface: "surfaceContainer",
    "surface-low": "surfaceContainerLow",
    "surface-highest": "surfaceContainerHighest",
    "on-bg": "onBackground",
    border: "outlineVariant",
  };
  const sameName = [
    "surface-variant on-surface-variant outline error on-error",
    "primary on-primary primary-container on-primary-container",
    "secondary-container on-secondary-container",
    "tertiary on-tertiary tertiary-container on-tertiary-container",
  ]
    .join(" ")
    .split(" ")
    .map((token) => [token, token.replace(/-(\w)/g, (_, c: string) => c.toUpperCase())] as const);
  const schemeMap = [...Object.entries(renamed), ...sameName].map(
    ([token, name]) => [`--gs-${token}`, name] as const,
  );
  const appMap: ReadonlyArray<readonly [string, string]> = [
    ["--gs-ok", "ok"],
    ["--gs-warn", "warn"],
    ["--gs-bad", "bad"],
    ["--gs-chip", "neutralChip"],
    ["--gs-on-chip", "onNeutralChip"],
  ];

  it.each(pairs)("%s: scheme and text-level colours agree", (scheme, schemeBlock, appBlock) => {
    const css = tokens(`:root[data-scheme="${scheme}"]`);
    const scheme_ = kotlinColors(schemeBlock);
    for (const [prop, name] of schemeMap) {
      expect(scheme_.get(name), `${schemeBlock}.${name} exists`).toMatch(/^#[0-9a-f]{6}$/);
      expect(css.get(prop), `${prop} vs ${schemeBlock}.${name}`).toBe(scheme_.get(name));
    }
    const app = kotlinColors(appBlock);
    for (const [prop, name] of appMap) {
      expect(app.get(name), `${appBlock}.${name} exists`).toMatch(/^#[0-9a-f]{6}$/);
      expect(css.get(prop), `${prop} vs ${appBlock}.${name}`).toBe(app.get(name));
    }
  });

  it("the --safety-* colours are the colours of object SafetyColors", () => {
    const start = themeKt.indexOf("object SafetyColors {");
    const kotlin = new Set(
      [
        ...themeKt.slice(start, themeKt.indexOf("\n}\n", start)).matchAll(/0xFF([0-9A-Fa-f]{6})/g),
      ].map((m) => `#${(m[1] ?? "").toLowerCase()}`),
    );
    // var(...) values reference another safety token and carry no colour of their own.
    const css = new Set(
      [...tokens(":root")]
        .filter(([name, value]) => name.startsWith("--safety-") && value.startsWith("#"))
        .map(([, value]) => value.toLowerCase()),
    );
    expect(kotlin.size).toBeGreaterThan(20);
    expect([...css].sort()).toEqual([...kotlin].sort());
  });
});

describe("Day status colours", () => {
  // spec: ui-appearance "text in the main monitoring states reaches 7:1"
  it.each(["--gs-ok", "--gs-warn", "--gs-bad"])(
    "%s reaches 7:1 on every Day background",
    (name) => {
      const t = tokens(':root[data-scheme="day"]');
      for (const surface of ["bg", "surface-low", "surface", "surface-highest"]) {
        expect(
          contrast(t.get(name)!, t.get(`--gs-${surface}`)!),
          `${name} on ${surface}`,
        ).toBeGreaterThanOrEqual(7);
      }
    },
  );
});

describe("storeThemeSetting", () => {
  it("writes the setting under the key the boot script reads", () => {
    const set = vi.fn();
    storeThemeSetting({ setItem: set }, "light");
    expect(set).toHaveBeenCalledWith(THEME_STORAGE_KEY, "light");
  });

  it("carries on when storage is blocked", () => {
    expect(() =>
      storeThemeSetting(
        {
          setItem: () => {
            throw new DOMException("blocked", "SecurityError");
          },
        },
        "dark",
      ),
    ).not.toThrow();
  });
});

describe("readThemeSetting", () => {
  it("returns a stored setting and nothing for junk or blocked storage", () => {
    expect(readThemeSetting({ getItem: () => "light" })).toBe("light");
    expect(readThemeSetting({ getItem: () => "purple" })).toBeNull();
    expect(readThemeSetting({ getItem: () => null })).toBeNull();
    expect(
      readThemeSetting({
        getItem: () => {
          throw new DOMException("blocked", "SecurityError");
        },
      }),
    ).toBeNull();
  });
});
