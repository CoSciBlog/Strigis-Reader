import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { languageNames } from "./messages";

export const themes = ["system", "light", "dark"] as const;
export const densities = ["comfortable", "compact"] as const;
export const accents = [
  "#8057B3",
  "#4669C6",
  "#157F9B",
  "#118577",
  "#508641",
  "#C97C22",
  "#CA5254",
  "#BB4B8F",
];
export const startPages = ["home", "settings", "about"] as const;
const languages = ["auto", ...Object.keys(languageNames)] as const;
export type Language = keyof typeof languageNames;
export interface Preferences {
  language: Language | "auto";
  theme: (typeof themes)[number];
  density: (typeof densities)[number];
  start: (typeof startPages)[number];
  accent: string;
  fontSize: number;
  reducedMotion: boolean;
  highContrast: boolean;
}
export const defaults: Readonly<Preferences> = {
  language: "auto",
  theme: "system",
  density: "comfortable",
  start: "home",
  accent: "#8057B3",
  fontSize: 100,
  reducedMotion: false,
  highContrast: false,
};
export function resolveLanguage(choice: Preferences["language"], locale: string): Language {
  if (choice !== "auto") return choice;
  const code = locale.toLowerCase().split("-")[0] ?? "";
  return Object.hasOwn(languageNames, code) ? (code as Language) : "en";
}
export function validAccent(value: unknown): value is string {
  return typeof value === "string" && /^#[a-f0-9]{6}$/i.test(value);
}
function validate(raw: Record<string, unknown>): Preferences {
  const size = raw.fontSize;
  return {
    language: (languages.find((v) => v === raw.language) ??
      defaults.language) as Preferences["language"],
    theme: themes.find((v) => v === raw.theme) ?? defaults.theme,
    density: densities.find((v) => v === raw.density) ?? defaults.density,
    start: startPages.find((v) => v === raw.start) ?? defaults.start,
    accent: validAccent(raw.accent) ? raw.accent.toUpperCase() : defaults.accent,
    fontSize:
      typeof size === "number" && size % 5 === 0 && size >= 85 && size <= 150
        ? size
        : defaults.fontSize,
    reducedMotion: raw.reducedMotion === true,
    highContrast: raw.highContrast === true,
  };
}

// This is the portable allowlist. Runtime details, paths and diagnostics stay out.
export function settingsDocument(settings: Preferences) {
  return { version: 2, settings: validate({ ...settings }) };
}
const key = "strigis.preferences";
const legacy = "strigis.preferences.v1";
export const cardWidths = [720, 1080, 2160] as const;
export type CardWidth = (typeof cardWidths)[number];
const cardKey = "strigis.statisticsWidth";
const sidebarKey = "strigis.sidebar";
const fullscreenKey = "strigis.fullscreen";
const sidebarDefaults = { desktop: true, tablet: false };
function object(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value))
    throw new Error("invalid settings");
  return value as Record<string, unknown>;
}
export function loadSettings(storage: Pick<Storage, "getItem">) {
  const current = storage.getItem(key);
  if (current !== null) {
    const doc = object(JSON.parse(current));
    if (typeof doc.version === "number" && doc.version > 2)
      return { settings: { ...defaults }, future: true };
    if (doc.version !== 2) throw new Error("invalid version");
    return { settings: validate(object(doc.settings)), future: false };
  }
  const old = storage.getItem(legacy);
  if (old === null) return { settings: { ...defaults }, future: false };
  const { language, theme } = object(JSON.parse(old));
  const settings = validate({ language, theme });
  return { settings, future: false, migrated: true };
}
export const usePreferences = defineStore("preferences", () => {
  const issue = ref<"storageError" | "futureVersion" | null>(null);
  const settings = ref<Preferences>({ ...defaults });
  // These layout choices belong to this display, outside the sync and backup document.
  const cardWidth = ref<CardWidth>(1080);
  const sidebar = ref({ ...sidebarDefaults });
  const fullscreen = ref(false);
  function save() {
    if (issue.value === "futureVersion") return;
    try {
      localStorage.setItem(key, JSON.stringify(settingsDocument(settings.value)));
      issue.value = null;
    } catch {
      issue.value = "storageError";
    }
  }
  try {
    const state = loadSettings(localStorage);
    settings.value = state.settings;
    if (state.future) issue.value = "futureVersion";
    if (state.migrated) save();
    fullscreen.value = localStorage.getItem(fullscreenKey) === "true";
    const width = Number(localStorage.getItem(cardKey));
    cardWidth.value = cardWidths.find((w) => w === width) ?? 1080;
    const saved = localStorage.getItem(sidebarKey);
    if (saved) {
      const layout = object(JSON.parse(saved));
      sidebar.value = { desktop: layout.desktop !== false, tablet: layout.tablet === true };
    }
  } catch {
    if (!issue.value) issue.value = "storageError";
  }
  watch(settings, save, { deep: true, flush: "sync" });
  watch(
    fullscreen,
    (enabled) => {
      try {
        localStorage.setItem(fullscreenKey, String(enabled));
      } catch {
        if (!issue.value) issue.value = "storageError";
      }
    },
    { flush: "sync" },
  );
  watch(
    sidebar,
    (layout) => {
      try {
        localStorage.setItem(sidebarKey, JSON.stringify(layout));
      } catch {
        if (!issue.value) issue.value = "storageError";
      }
    },
    { deep: true, flush: "sync" },
  );
  watch(
    cardWidth,
    (width) => {
      try {
        localStorage.setItem(cardKey, String(width));
      } catch {
        if (!issue.value) issue.value = "storageError";
      }
    },
    { flush: "sync" },
  );
  function reset() {
    fullscreen.value = false;
    cardWidth.value = 1080;
    settings.value = { ...defaults };
    sidebar.value = { ...sidebarDefaults };
  }
  return { settings, sidebar, cardWidth, fullscreen, issue, reset };
});
