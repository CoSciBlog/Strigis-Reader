import { invoke, isTauri } from "@tauri-apps/api/core";
import { ref, shallowRef } from "vue";
import type { Page } from "../navigation";
export const levels = ["trace", "debug", "info", "warn", "error"] as const;
export type Level = (typeof levels)[number];
export const systems = [
  "application",
  "ui",
  "reader",
  "library",
  "database",
  "synchronization",
  "network",
  "opds",
  "backup",
  "tts",
  "storage",
  "android",
  "windows",
] as const;
export interface Policy {
  enabled: boolean;
  level: Level;
  keep: number;
  retentionDays?: number;
}
export interface Entry {
  id: number;
  at: number;
  level: Level;
  event: string;
  subsystem: string;
}
export interface Sample {
  metrics: {
    last: Record<string, number>;
    tasks: Record<string, number>;
    queries: number;
    peak: number;
    memory?: number;
    slow: { at: number; kind: string; ms: number }[];
  };
  network: string;
  entries: Entry[];
  failed: boolean;
}
export interface System {
  built: number;
  debug: boolean;
  webview?: string;
  osVersion?: string;
  features: string[];
  capabilities: string[];
}
export interface Database {
  version: number;
  target: number;
  ok: boolean;
  size?: number;
  tables: Record<string, number>;
}
export interface ReaderSnapshot {
  format: string;
  adapter: string;
  capabilities: string[];
  open: number;
  render: number;
  position: string;
  page: string;
  cache: number;
  bytes: number;
  failures: number;
}
export const lastReader = shallowRef<ReaderSnapshot>();
export const policy = shallowRef<Policy>({ enabled: false, level: "info", keep: 500 });
export const problem = ref(false);
export const logRevision = ref(0);
export const native = isTauri();
export function command<T>(op: string, args: object = {}) {
  return invoke<T>("developer", { request: { op, ...args } });
}
type Signal =
  "mounted" | Page | "exception" | "rejection" | "renderFailed" | "rebuilt" | "reloaded";
export function signal(kind: Signal) {
  if (policy.value.enabled)
    void command("signal", { kind }).catch(() => {
      problem.value = true;
    });
}
export async function initialize() {
  if (!native) return;
  try {
    const initial = await command<Policy>("policy");
    if (typeof initial?.enabled !== "boolean") throw Error();
    policy.value = initial;
    if (initial.enabled) requestAnimationFrame(() => signal("mounted"));
  } catch {
    problem.value = true;
  }
}
export async function configure(c: Policy) {
  policy.value = await command<Policy>("configure", { config: { ...c } });
  if (!policy.value.enabled) lastReader.value = undefined;
  problem.value = false;
}
export function filterEntries(entries: Entry[], level: string, system: string, query: string) {
  const needle = query.trim().toLowerCase();
  return entries.filter(
    (e) =>
      (!level || level === e.level) &&
      (!system || system === e.subsystem) &&
      (!needle ||
        [e.level, e.event, e.subsystem, new Date(e.at).toISOString()].some((v) =>
          v.includes(needle),
        )),
  );
}
export function mergeEntries(previous: Entry[], incoming: Entry[], keep: number) {
  const newest = previous[0]?.id ?? 0;
  return [...incoming.filter((e) => e.id > newest), ...previous].slice(0, keep);
}
export function recentFailure(code?: string) {
  return !!code && !["ok", "review", "tested", "cancelled"].includes(code);
}
