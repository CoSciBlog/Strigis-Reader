import { defineStore } from "pinia";
import { ref, watch } from "vue";
import type { messages } from "./messages";

export const languages = { en: "English", de: "Deutsch" } satisfies Record<
  keyof typeof messages,
  string
>;
export const themes = ["system", "light", "dark"] as const;
type Language = keyof typeof languages;
type Theme = (typeof themes)[number];

export function parsePreferences(
  raw: string | null,
  locale: string,
): { language: Language; theme: Theme } {
  const data: unknown = raw && JSON.parse(raw);
  const values = (data && typeof data === "object" ? data : {}) as Record<string, unknown>;
  const fallback = locale.toLowerCase().split("-")[0];
  const language =
    Object.keys(languages).find((code) => code === values.language) ??
    Object.keys(languages).find((code) => code === fallback) ??
    "en";
  return {
    language: language as Language,
    theme: themes.find((theme) => theme === values.theme) ?? "system",
  };
}

const key = "strigis.preferences.v1";
export const usePreferences = defineStore("preferences", () => {
  const storageError = ref(false);
  let initial: ReturnType<typeof parsePreferences>;
  try {
    initial = parsePreferences(localStorage.getItem(key), navigator.language);
  } catch {
    initial = parsePreferences(null, navigator.language);
    storageError.value = true;
  }
  const language = ref(initial.language);
  const theme = ref(initial.theme);
  watch([language, theme], () => {
    try {
      localStorage.setItem(key, JSON.stringify({ language: language.value, theme: theme.value }));
      storageError.value = false;
    } catch {
      storageError.value = true;
    }
  });
  return { language, theme, storageError };
});
