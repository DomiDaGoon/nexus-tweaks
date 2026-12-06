/**
 * Interface languages.
 * English is the source language (text in the code) and the default for new installs.
 * Every other language is a dictionary "English text → translation"; anything missing
 * falls back to English. The choice is stored locally; switching reloads the window.
 */
import de from "../locales/de";
import es from "../locales/es";
import fr from "../locales/fr";
import it from "../locales/it";
import pt from "../locales/pt";
import pl from "../locales/pl";
import tr from "../locales/tr";
import ru from "../locales/ru";
import nl from "../locales/nl";
import uk from "../locales/uk";

export type Dict = Record<string, string>;

export const LANGUAGES: Array<{ code: string; name: string; english: string }> = [
  { code: "en", name: "English", english: "English" },
  { code: "de", name: "Deutsch", english: "German" },
  { code: "es", name: "Español", english: "Spanish" },
  { code: "fr", name: "Français", english: "French" },
  { code: "it", name: "Italiano", english: "Italian" },
  { code: "pt", name: "Português (Brasil)", english: "Portuguese" },
  { code: "pl", name: "Polski", english: "Polish" },
  { code: "tr", name: "Türkçe", english: "Turkish" },
  { code: "ru", name: "Русский", english: "Russian" },
  { code: "uk", name: "Українська", english: "Ukrainian" },
  { code: "nl", name: "Nederlands", english: "Dutch" },
];

const DICTS: Record<string, Dict> = { en: {}, de, es, fr, it, pt, pl, tr, ru, nl, uk };
const KEY = "wrath.lang";

function detect(): string {
  try {
    const v = localStorage.getItem(KEY);
    if (v && DICTS[v]) return v;
  } catch {
    /* storage unavailable */
  }
  return "en";
}

export const lang: string = detect();
const dict: Dict = DICTS[lang] ?? {};
if (typeof document !== "undefined") document.documentElement.lang = lang;

/** Number/date formatting locale for the current language. */
export const locale: string = lang === "pt" ? "pt-BR" : lang === "en" ? "en-GB" : lang;

/** Translate an English source text. `{name}` placeholders are filled from `vars`. */
export function t(s: string, vars?: Record<string, string | number>): string {
  let out = dict[s] ?? s;
  if (vars) for (const [k, v] of Object.entries(vars)) out = out.split(`{${k}}`).join(String(v));
  return out;
}

export function setLanguage(code: string): void {
  if (!DICTS[code] || code === lang) return;
  try {
    localStorage.setItem(KEY, code);
  } catch {
    return;
  }
  window.location.reload();
}
