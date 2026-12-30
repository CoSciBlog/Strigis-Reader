import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { contrastRatio } from "../theme";
import { type ReaderMenu, readerMenu } from "./menu";
import type { Fit, Layout } from "./types";

export const formats = ["EPUB", "PDF", "CBZ", "FB2", "TXT", "MOBI", "AZW3"];
export const ranges = {
  size: [80, 200, 5],
  headingImageSize: [50, 200, 10],
  weight: [300, 900, 100],
  line: [1, 2.5, 0.05],
  letter: [-0.03, 0.2, 0.01],
  word: [0, 0.8, 0.05],
  paragraph: [0, 3, 0.05],
  indent: [0, 4, 0.1],
  left: [0, 25, 1],
  right: [0, 25, 1],
  top: [0, 16, 1],
  bottom: [0, 16, 1],
  zoom: [1, 4, 0.25],
  brightness: [40, 120, 5],
  dim: [0, 65, 5],
  warmth: [0, 100, 5],
  rate: [0.5, 2, 0.1],
  pitch: [0.5, 2, 0.1],
  sleep: [0, 120, 5],
  wpm: [60, 1000, 10],
  group: [1, 5, 1],
  rapidSize: [18, 80, 2],
  pace: [60, 600, 10],
} as const;
export const visualSeconds = { manualVisual: 0, visual10: 10, visual20: 20, visual30: 30 };
export const choices = {
  family: ["serif", "system", "sans", "mono", "imported"],
  align: ["start", "center", "end", "justify"],
  orientation: ["auto", "portrait", "landscape"],
  screenMode: ["appScreen", "fullscreen", "windowed"],
  transition: ["instant", "fade", "slide"],
  flow: ["paged", "scroll"],
  fixed: ["single", "spread", "scroll"],
  fit: ["screen", "width", "height"],
  rapidMode: ["flash", "inText"],
  visualTiming: Object.keys(visualSeconds),
};
export const themes = {
  light: { paper: "#fffdf8", ink: "#202334", mark: "#ffd78a" },
  dark: { paper: "#191b26", ink: "#e8e5df", mark: "#ffc768" },
  sepia: { paper: "#f5e5c4", ink: "#482e1f", mark: "#ffbc71" },
  eink: { paper: "#ffffff", ink: "#000000", mark: "#cdcdcd", transition: "instant", weight: 500 },
};
export const base = {
  ...themes.light,
  family: "serif",
  size: 115,
  weight: 400,
  line: 1.75,
  letter: 0,
  word: 0,
  paragraph: 0.85,
  indent: 0,
  align: "start",
  left: 6,
  right: 6,
  top: 3,
  bottom: 3,
  hyphen: false,
  rtl: false,
  flow: "paged" as Layout,
  fixed: "single" as Layout,
  fit: "screen" as Fit,
  fitImages: false,
  headingImageSize: 100,
  ignoreBookCss: false,
  enlargeImages: false,
  zoom: 1,
  orientation: "auto",
  screenMode: "appScreen",
  systemBarsWithMenus: false,
  transition: "instant",
  brightness: 100,
  dim: 0,
  warmth: 0,
  awake: false,
  voice: "",
  rate: 1,
  pitch: 1,
  sleep: 0,
  advance: true,
  wpm: 300,
  rapidMode: "flash" as "flash" | "inText",
  visualTiming: "manualVisual" as keyof typeof visualSeconds,
  group: 1,
  rapidSize: 44,
  rapidPaper: "#181a29",
  rapidInk: "#ffffff",
  pivot: "#ffbf72",
  sentence: true,
  paragraphPause: true,
  pagePause: false,
  pace: 220,
};
export type Profile = typeof base;
export type Field = keyof Profile;
export type Patch = Partial<Profile>;
export function rapidFields({ rapidMode, flow }: Profile): Field[] {
  const fields: Field[] = ["wpm", "sentence", "paragraphPause"];
  if (rapidMode === "inText" && flow === "paged") fields.push("pagePause");
  fields.push("advance");
  if (rapidMode === "inText") fields.push("mark");
  else fields.push("group", "visualTiming", "rapidSize", "rapidPaper", "rapidInk", "pivot");
  return fields;
}
export const widgetNames = [
  "title",
  "chapter",
  "page",
  "pages",
  "progress",
  "local",
  "position",
  "chapterTime",
  "bookTime",
  "clock",
  "battery",
  "elapsed",
  "speed",
] as const;
export type WidgetName = (typeof widgetNames)[number];
export const widgetRows = {
  top: ["topLeft", "topCenter", "topRight"],
  bottom: ["bottomLeft", "bottomCenter", "bottomRight"],
} as const;
export const widgetZones = [...widgetRows.top, ...widgetRows.bottom];
export type WidgetZone = (typeof widgetZones)[number];

export interface Widget {
  zones: WidgetZone[];
  overlayZones: WidgetZone[];
  label: boolean;
  size: number;
  color: string;
  opacity: number;
}
export function widgetDefault(id: WidgetName): Widget {
  return {
    zones:
      id === "title"
        ? ["topLeft"]
        : ["chapter", "page", "pages", "progress", "position"].includes(id)
          ? ["bottomCenter"]
          : [],
    overlayZones: [],
    label: false,
    size: id === "title" ? 16 : 14,
    color: "",
    opacity: 100,
  };
}
export const bindings = {
  leftTap: "back",
  centerTap: "none",
  rightTap: "forward",
  swipeLeft: "forward",
  swipeRight: "back",
  doubleTap: "focus",
  ArrowLeft: "back",
  ArrowRight: "forward",
  PageUp: "prev",
  PageDown: "next",
  Space: "next",
  Home: "first",
  End: "last",
  ShiftLeft: "prevChapter",
  ShiftRight: "nextChapter",
  KeyF: "focus",
  KeyM: "full",
  KeyT: "listen",
  KeyR: "rapid",
  wheelUp: "prev",
  wheelDown: "next",
  middle: "none",
  secondary: "none",
  volumeUp: "prev",
  volumeDown: "next",
  padLeft: "back",
  padRight: "forward",
  padA: "next",
  padB: "prev",
};
export type Input = keyof typeof bindings;
export const actions = [
  "none",
  "prev",
  "next",
  "back",
  "forward",
  "larger",
  "smaller",
  "scrollUp",
  "scrollDown",
  "prevChapter",
  "nextChapter",
  "first",
  "last",
  "focus",
  "full",
  "contents",
  "layout",
  "listen",
  "rapid",
];
export const defaultControls = {
  ...bindings,
  edge: 18,
  volume: false,
  pad: false,
  pinch: true,
  hideBars: false,
};
export type Controls = typeof defaultControls;
export const volumePresets = [
  { id: "pages", volumeUp: bindings.volumeUp, volumeDown: bindings.volumeDown },
  { id: "size", volumeUp: "larger", volumeDown: "smaller" },
  { id: "scroll", volumeUp: "scrollUp", volumeDown: "scrollDown" },
] as const;
export function volumePreset(controls: Controls) {
  return (
    volumePresets.find(
      (pair) => pair.volumeUp === controls.volumeUp && pair.volumeDown === controls.volumeDown,
    )?.id ?? "custom"
  );
}
export function actionFor(input: Input, controls: Controls, rtl: boolean) {
  if (input === "centerTap" && controls.hideBars) return "toggleBars";
  const value = controls[input];
  if (value === "forward" || value === "back")
    return (value === "forward") !== rtl ? "next" : "prev";
  return value;
}
export function keyboard(event: KeyboardEvent): Input | undefined {
  if (event.altKey || event.ctrlKey || event.metaKey || event.isComposing) return;
  if (event.shiftKey)
    return event.code === "ArrowLeft"
      ? "ShiftLeft"
      : event.code === "ArrowRight"
        ? "ShiftRight"
        : undefined;
  if (
    /^(ArrowLeft|ArrowRight|PageUp|PageDown|Space|Home|End|KeyF|KeyM|KeyT|KeyR)$/.test(event.code)
  )
    return event.code as Input;
}

export const progressPositions = ["off", "footer", "top", "bottom", "left", "right"] as const;
export type ProgressPosition = (typeof progressPositions)[number];
export interface ProgressBarSettings {
  position: ProgressPosition;
  scope: "book" | "chapter";
  markers: boolean;
}

interface DocumentV1 {
  version: 1;
  menu: ReaderMenu;
  progressBar: ProgressBarSettings;
  overlayEnabled: boolean;
  layers: Record<string, Patch>;
  saved: { name: string; profile: Patch }[];
  controls: Controls;
  widgets: Record<WidgetName, Widget>;
}
function object(v: unknown): Record<string, unknown> {
  return v && typeof v === "object" && !Array.isArray(v) ? (v as Record<string, unknown>) : {};
}
function valid(value: unknown, min: number, max: number): value is number {
  return typeof value === "number" && value >= min && value <= max;
}
const color = (v: unknown): v is string => typeof v === "string" && /^#[a-f0-9]{6}$/i.test(v);
export function clean(raw: unknown) {
  const input = object(raw),
    out: Patch = {};
  for (const k of Object.keys(base) as Field[]) {
    const v = input[k];
    if (k in ranges) {
      const [min, max] = ranges[k as keyof typeof ranges];
      if (!valid(v, min, max)) continue;
    } else if (k in choices) {
      if (typeof v !== "string" || !choices[k as keyof typeof choices].includes(v)) continue;
    } else if (k === "voice") {
      if (typeof v !== "string" || v.length > 1024) continue;
    } else if (typeof base[k] === "boolean" ? typeof v !== "boolean" : !color(v)) continue;
    Object.assign(out, { [k]: v });
  }
  return out;
}
export function documentV1(raw?: unknown): DocumentV1 {
  const input = object(raw);
  if (input.version !== undefined && input.version !== 1) throw Error("version");
  const layers: Record<string, Patch> = {};
  for (const [k, v] of Object.entries(object(input.layers)))
    if (k === "global" || formats.includes(k) || /^book-[a-zA-Z0-9-]{1,80}$/.test(k))
      layers[k] = clean(v);
  const controls = { ...defaultControls };
  const c = object(input.controls);
  for (const key of Object.keys(bindings) as Input[]) {
    const value = c[key];
    if (typeof value === "string" && actions.includes(value)) controls[key] = value;
  }
  for (const key of ["volume", "pad", "pinch", "hideBars"] as const)
    if (typeof c[key] === "boolean") controls[key] = c[key];
  if (valid(c.edge, 10, 40)) controls.edge = c.edge;
  const widgets = {} as DocumentV1["widgets"];
  for (const id of widgetNames) {
    const w = object(object(input.widgets)[id]),
      v = widgetDefault(id);
    const zones = w.zones;
    if (Array.isArray(zones)) {
      v.zones = widgetZones.filter((zone) => zones.includes(zone));
      const overlayZones = w.overlayZones;
      if (Array.isArray(overlayZones))
        v.overlayZones = widgetZones.filter((zone) => overlayZones.includes(zone));
      else if (w.keepVisible === true) v.overlayZones = [...v.zones];
    } else {
      // Earlier profiles stored one toolbar or overlay placement per widget.
      const place = w.place ?? (id === "title" ? "header" : "footer");
      const align = w.align ?? (id === "title" ? "start" : "center");
      const row = place === "header" || place === "upper" ? widgetRows.top : widgetRows.bottom;
      const column = align === "start" ? 0 : align === "end" ? 2 : 1;
      const visible = typeof w.visible === "boolean" ? w.visible : v.zones.length > 0;
      v.zones = visible ? [row[column]] : [];
      if (w.place === "upper" || w.place === "lower") v.overlayZones = [...v.zones];
    }
    if (typeof w.label === "boolean") v.label = w.label;
    if (valid(w.size, 10, 32)) v.size = w.size;
    if (valid(w.opacity, 10, 100)) v.opacity = w.opacity;
    if (color(w.color)) v.color = w.color;
    widgets[id] = v;
  }
  // Preserve previous opt-ins and intentionally empty overlays across upgrades.
  const hasOverlay = widgetNames.some((id) => widgets[id].overlayZones.length > 0);
  const overlayEnabled =
    input.overlayEnabled === true || (input.overlayEnabled === undefined && hasOverlay);
  if (input.overlayEnabled === undefined && !hasOverlay) {
    for (const id of ["battery", "clock", "position"] as const)
      widgets[id].overlayZones = ["topRight"];
  }
  const saved: DocumentV1["saved"] = [];
  if (Array.isArray(input.saved))
    for (const item of input.saved.slice(0, 40)) {
      const { name, profile } = object(item);
      if (typeof name === "string" && name.trim())
        saved.push({ name: name.slice(0, 50), profile: clean(profile) });
    }
  const bar = object(input.progressBar);
  const progressBar: ProgressBarSettings = {
    position:
      progressPositions.find((p) => p === bar.position) ??
      (widgets.progress.zones.length ? "footer" : "off"),
    scope: bar.scope === "chapter" ? "chapter" : "book",
    markers: bar.markers !== false,
  };
  const menu = readerMenu(object(input.menu));
  return { version: 1, layers, controls, widgets, overlayEnabled, progressBar, menu, saved };
}
export function resolveProfile(doc: DocumentV1, format = "", book = ""): Profile {
  return { ...base, ...doc.layers.global, ...doc.layers[format], ...doc.layers[book] };
}
export const profileKey = "strigis.reading.v1";
export const useReading = defineStore("reading", () => {
  const data = ref(documentV1());
  const issue = ref("");
  try {
    const source = localStorage.getItem(profileKey);
    if (source) data.value = documentV1(JSON.parse(source));
  } catch (e) {
    issue.value = e instanceof Error && e.message === "version" ? "futureVersion" : "storageError";
  }
  watch(
    data,
    () => {
      if (issue.value === "futureVersion") return;
      try {
        localStorage.setItem(profileKey, JSON.stringify(data.value));
        issue.value = "";
      } catch {
        issue.value = "storageError";
      }
    },
    { deep: true },
  );
  function change(scope: string, patch: Patch) {
    data.value.layers[scope] = { ...data.value.layers[scope], ...clean(patch) };
  }
  function save(name: string, profile: Profile) {
    const entries = data.value.saved.filter((v) => v.name !== name);
    data.value.saved = [{ name, profile: clean(profile) }, ...entries].slice(0, 40);
  }
  return { data, issue, change, save };
});
const families: Record<string, string> = {
  serif: "Georgia, serif",
  sans: "Arial, sans-serif",
  mono: "monospace",
  system: "system-ui",
  imported: "StrigisLocal, serif",
};
export function typography(p: Profile) {
  return {
    "--paper": p.paper,
    "--text": p.ink,
    "--mark": p.mark,
    "--mark-text": contrastRatio(p.mark, "#000000") >= 4.5 ? "#000000" : "#ffffff",
    "--family": families[p.family],
    "--weight": p.weight,
    "--leading": p.line,
    "--letters": `${p.letter}em`,
    "--words": `${p.word}em`,
    "--space": `${p.paragraph}em`,
    "--indent": `${p.indent}em`,
    "--align": p.align,
    "--hyphens": p.hyphen ? "auto" : "manual",
    "--gap-width": `${p.left + p.right}cqw`,
    "--text-fraction": (100 - p.left - p.right) / 100,
    "--left": `${p.left}%`,
    "--right": `${p.right}%`,
    "--top": `${p.top}cqh`,
    "--bottom": `${p.bottom}cqh`,
    "--reading-size": `${p.size}%`,
    "--heading-image-scale": p.headingImageSize / 100,
  };
}
