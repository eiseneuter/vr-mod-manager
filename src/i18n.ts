// Language support (German / English).
//
// Texts in the code stay German and are wrapped in tr("..."). The German text is the key; the English
// translation lives in i18n_en.ts. A missing translation falls back to German, so nothing ever breaks.
// Placeholders: tr("{n} Spiele gefunden", { n: 3 }) – the same {name} must appear in the English text.

import { EN } from "./i18n_en";

export type Lang = "de" | "en";

const STORAGE_KEY = "vrmm_lang";
let current: Lang = "de";

export function setCurrentLang(lang: Lang) {
  current = lang;
}

export function getCurrentLang(): Lang {
  return current;
}

/** Stored choice, otherwise the system language (German systems get German, all others English). */
export function detectLang(): Lang {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === "de" || stored === "en") return stored;
  } catch {
    // ignore
  }
  const nav = (typeof navigator !== "undefined" && (navigator.language || "")) || "";
  return nav.toLowerCase().startsWith("de") ? "de" : "en";
}

export function storeLang(lang: Lang) {
  try {
    localStorage.setItem(STORAGE_KEY, lang);
  } catch {
    // ignore
  }
}

/** Translate a German UI text. */
export function tr(de: string, vars?: Record<string, string | number | null | undefined>): string {
  let s = current === "en" ? EN[de] ?? de : de;
  if (vars) {
    s = s.replace(/\{(\w+)\}/g, (m, k: string) => (k in vars ? String(vars[k] ?? "") : m));
  }
  return s;
}

/** Locale for number/date formatting. */
export function uiLocale(): string {
  return current === "en" ? "en-GB" : "de-DE";
}
