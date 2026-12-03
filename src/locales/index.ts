import { createI18n } from "vue-i18n";
import ptBR from "./pt-BR.json";
import en from "./en.json";
import es from "./es.json";
import type { LanguagePreference } from "@/types";

export type Locale = "pt-BR" | "en" | "es";
export const SUPPORTED_LOCALES: Locale[] = ["pt-BR", "en", "es"];

export function resolveLocale(pref: LanguagePreference): Locale {
  if (pref !== "auto") return pref;
  for (const lang of navigator.languages ?? [navigator.language]) {
    const l = lang.toLowerCase();
    if (l.startsWith("pt")) return "pt-BR";
    if (l.startsWith("es")) return "es";
    if (l.startsWith("en")) return "en";
  }
  return "pt-BR";
}

export const i18n = createI18n<[typeof ptBR], Locale, false>({
  legacy: false,
  locale: resolveLocale("auto"),
  fallbackLocale: "pt-BR",
  messages: { "pt-BR": ptBR, en, es },
});

export function setLocale(locale: Locale) {
  i18n.global.locale.value = locale;
  document.documentElement.lang = locale;
}
