import de from "./locales/de.json";
import en from "./locales/en.json";

export const messages = { en, de } satisfies Record<string, typeof en>;
export const languageNames = { en: "English", de: "Deutsch" } satisfies Record<
  keyof typeof messages,
  string
>;
