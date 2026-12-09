// Dil (TR/EN) ve tema (acik/koyu): varsayilan "auto" sistemden okunur, elle secim localStorage'da kalir.
import en from "./locales/en.json";

export type Lang = "tr" | "en";
export type LangPref = "auto" | Lang;
export type ThemePref = "auto" | "light" | "dark";

const EN: Record<string, string> = en;
let lang: Lang = "tr";

function read<T extends string>(key: string, allowed: readonly T[]): T {
  try {
    const v = localStorage.getItem(key) as T | null;
    return v && allowed.includes(v) ? v : (allowed[0] as T);
  } catch {
    return allowed[0] as T;
  }
}

function save(key: string, v: string) {
  try {
    localStorage.setItem(key, v);
  } catch {
    // Depolama kapaliysa tercih yalniz bu oturumda gecerli kalir.
  }
}

export const systemLang = (): Lang => ((navigator.language || "").toLowerCase().startsWith("tr") ? "tr" : "en");
export const getLang = () => lang;
export const locale = () => (lang === "en" ? "en-US" : "tr-TR");

/** Anahtar Turkce metnin kendisidir; EN'de karsiligi yoksa Turkce gosterilir. `{ad}` yer tutuculari doldurulur. */
export function t(s: string, vars?: Record<string, string | number>): string {
  let out = lang === "en" ? EN[s] ?? s : s;
  if (vars) for (const [k, v] of Object.entries(vars)) out = out.split(`{${k}}`).join(String(v));
  return out;
}

export function applyLang(pref: LangPref): Lang {
  lang = pref === "auto" ? systemLang() : pref;
  document.documentElement.lang = lang;
  return lang;
}

const darkQuery = () => window.matchMedia("(prefers-color-scheme: dark)");

export function applyTheme(pref: ThemePref) {
  document.documentElement.dataset.theme = pref === "auto" ? (darkQuery().matches ? "dark" : "light") : pref;
}

export function watchSystemTheme(cb: () => void) {
  const q = darkQuery();
  q.addEventListener("change", cb);
  return () => q.removeEventListener("change", cb);
}

export const loadLangPref = () => read<LangPref>("rf.lang", ["auto", "tr", "en"]);
export const loadThemePref = () => read<ThemePref>("rf.theme", ["auto", "dark", "light"]);
export const saveLangPref = (p: LangPref) => save("rf.lang", p);
export const saveThemePref = (p: ThemePref) => save("rf.theme", p);
