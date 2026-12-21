import { invoke, isTauri } from "@tauri-apps/api/core";
import { defineStore } from "pinia";
import { computed, nextTick, ref } from "vue";
import { type Preferences, settingsDocument, usePreferences } from "../preferences";
import { clean, documentV1, type Patch, useReading } from "../reader/profiles";

export const categories = [
  "progress",
  "bookmarks",
  "highlights",
  "notes",
  "sessions",
  "statistics",
  "goals",
  "profiles",
  "settings",
  "appearance",
  "metadata",
  "collections",
  "favorites",
  "history",
] as const;
export type Category = (typeof categories)[number];
export function newProfile(library = "") {
  return {
    id: "",
    name: "",
    provider: "webdav",
    server: "",
    directory: "",
    library,
    profile: "reading",
    encrypted: false,
    enabled: false,
    timeout: 30,
    interval: 0,
    wifi: false,
    mobile: false,
    startup: false,
    resume: false,
    onClose: false,
    categories: ["progress", "bookmarks"] as Category[],
  };
}
export type Profile = ReturnType<typeof newProfile>;
interface Identity {
  fingerprint: string;
  work: string;
  identifier: string;
  format: string;
}
interface FileItem {
  id: string;
  title: string;
  identity: Identity;
}
interface Conflict {
  fingerprint?: string;
  key: string;
  revision: number;
  merge: boolean;
  choice: string;
  preferred: string;
  here: number;
  there: number;
  local_deleted: boolean;
  remote_deleted: boolean;
  local_summary: unknown;
  remote_summary: unknown;
}
interface Log {
  probe?: number | null;
  at: number;
  result: string;
  http: number | null;
  retries: number;
}
export interface Account {
  scheduleError?: boolean;
  needsLogin?: boolean;
  config: Profile;
  report: Partial<Log> & {
    duration?: number;
    metrics?: { uploaded: number; downloaded: number; bytes: number };
  };
  success: number | null;
  pending: number;
  requested: number;
  missing: Identity[];
  files?: FileItem[];
  conflicts: Conflict[];
  events: Log[];
}
export function bridge<T>(op: string, args: object = {}) {
  return invoke<T>("cloud", { request: { op, ...args } });
}
function strip(layer: Patch) {
  const copy = clean(layer);
  delete copy.voice;
  return copy;
}
export function preferences(settings: Preferences, reading: ReturnType<typeof documentV1>) {
  const { language, start, ...appearance } = settingsDocument(settings).settings;
  const profiles = documentV1(reading);
  const books: Record<string, Patch> = {};
  for (const [key, layer] of Object.entries(profiles.layers)) {
    if (key.startsWith("book-")) {
      books[key.slice(5)] = strip(layer);
      delete profiles.layers[key];
    } else profiles.layers[key] = strip(layer);
  }
  for (const entry of profiles.saved) entry.profile = strip(entry.profile);
  return { settings: { language, start }, appearance, profiles, books };
}
type Trigger = "startup" | "resume" | "onClose" | "interval" | "online";
export function due(a: Account, trigger: Trigger, stamp: number) {
  const p = a.config;
  if (!p.enabled) return false;
  if (trigger === "online") return !!a.requested;
  if (trigger === "interval")
    return !!p.interval && stamp - (a.report.at ?? 0) >= p.interval * 60000;
  return p[trigger] || (!!a.requested && (trigger === "startup" || trigger === "resume"));
}
export const useCloud = defineStore("cloud", () => {
  const app = usePreferences(),
    reader = useReading();
  const accounts = ref<Account[]>([]);
  const running = ref("");
  const error = ref("");
  const reviews = computed(() =>
    accounts.value.reduce((n, a) => n + a.conflicts.length + a.missing.length, 0),
  );
  const pending = computed(() => accounts.value.reduce((n, a) => n + a.pending, 0));
  function portable() {
    return app.issue === "futureVersion" || reader.issue === "futureVersion"
      ? null
      : preferences(app.settings, reader.data);
  }
  async function refresh() {
    if (!isTauri()) return;
    accounts.value = await bridge<Account[]>("list", { portable: portable() });
  }
  let loading: Promise<void> | undefined;
  function load() {
    if (!loading)
      loading = refresh().finally(() => {
        loading = undefined;
      });
    return loading;
  }
  function apply(remote: Partial<ReturnType<typeof preferences>>) {
    const prefs = app.settings;
    if (remote.settings) {
      const { language, start } = remote.settings;
      app.settings = settingsDocument({ ...prefs, language, start }).settings;
    }
    if (remote.appearance) {
      const { theme, density, accent, fontSize, reducedMotion, highContrast } = remote.appearance;
      app.settings = settingsDocument({
        ...app.settings,
        theme,
        density,
        accent,
        fontSize,
        reducedMotion,
        highContrast,
      }).settings;
    }
    if (remote.profiles) {
      const doc = documentV1(remote.profiles);
      for (const k of Object.keys(doc.layers)) {
        if (k.startsWith("book-")) delete doc.layers[k];
        else doc.layers[k] = strip(doc.layers[k] ?? {});
      }
      for (const [k, v] of Object.entries(reader.data.layers)) {
        if (k.startsWith("book-")) doc.layers[k] = v;
        else if (v.voice) doc.layers[k] = { ...doc.layers[k], voice: v.voice };
      }
      for (const item of doc.saved) item.profile = strip(item.profile);
      reader.data = doc;
    }
    for (const [id, layer] of Object.entries(remote.books ?? {})) {
      const key = `book-${id}`;
      const voice = reader.data.layers[key]?.voice;
      if (layer) reader.data.layers[key] = { ...strip(layer), ...(voice ? { voice } : {}) };
      else delete reader.data.layers[key];
    }
  }
  async function recoverPreferences() {
    const item = await invoke<{ ticket: string; data: Parameters<typeof apply>[0] } | null>(
      "backup",
      { request: { op: "pending" } },
    );
    if (!item?.ticket) return;
    if (!portable()) throw Error("version");
    apply(item.data);
    await nextTick();
    if (reader.issue || app.issue) throw Error("database");
    await invoke("backup", { request: { op: "acknowledge", ticket: item.ticket } });
  }
  async function sync(id: string, test = false) {
    if (running.value) return;
    running.value = id;
    error.value = "";
    try {
      await loading;
      const before = portable();
      const response = await bridge<Partial<ReturnType<typeof preferences>> | null>(
        test ? "test" : "run",
        { id, portable: before },
      );
      if (response && before) {
        if (JSON.stringify(before) !== JSON.stringify(portable())) throw Error("changed");
        apply(response);
      }
    } catch (e) {
      error.value = code(e);
    } finally {
      try {
        await refresh();
      } catch (e) {
        error.value = code(e);
      }
      running.value = "";
    }
  }
  function code(e: unknown) {
    return e instanceof Error ? e.message : typeof e === "string" ? e : "database";
  }
  async function trigger(reason: Trigger, library?: string) {
    if (!isTauri() || running.value || document.hidden || document.querySelector(".reader[open]"))
      return;
    try {
      if (reason === "startup") await recoverPreferences();
      if (reason === "startup" || reason === "resume" || reason === "onClose") await load();
      for (const a of accounts.value) {
        if ((!library || library === a.config.library) && due(a, reason, Date.now()))
          await sync(a.config.id);
      }
    } catch (e) {
      error.value = code(e);
    }
  }
  return {
    portable,
    recoverPreferences,
    accounts,
    running,
    error,
    reviews,
    pending,
    load,
    sync,
    trigger,
    code,
  };
});
