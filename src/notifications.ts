import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";
import type { Progress } from "./catalog";

export interface Notice {
  key: string;
  name?: string;
  detailKey?: string;
  params?: Record<string, string>;
  report?: Progress;
  error?: boolean;
  link?: { href: string; label: string };
}
interface Entry extends Notice {
  id: number;
  time: number;
}

// Keep names and reading activity in memory only. Active work lives in the
// directory and sync stores and must never be evicted by the history limit.
export const useNotifications = defineStore("notifications", () => {
  const entries = shallowRef<Entry[]>([]);
  const open = ref(false);
  const seen = ref(0);
  let serial = 0;
  const unread = computed(() => entries.value.filter((entry) => entry.id > seen.value).length);
  function show(visible: boolean) {
    open.value = visible;
    if (visible) seen.value = serial;
  }
  function post(notice: Notice) {
    const entry = { ...notice, id: ++serial, time: Date.now() };
    entries.value = [entry, ...entries.value.slice(0, 49)];
    if (open.value) seen.value = serial;
  }
  function dismiss(id?: number) {
    entries.value = id === undefined ? [] : entries.value.filter((item) => item.id !== id);
  }
  function result(report: Progress, name?: string) {
    const error = !!(
      report.failed ||
      report.denied ||
      report.invalid ||
      report.networkError ||
      report.artwork
    );
    const key = report.downloadTotal
      ? report.cancelled
        ? "shelf.downloadStopped"
        : error
          ? "shelf.downloadPartial"
          : "shelf.downloadDone"
      : report.cancelled
        ? "shelf.stopped"
        : error
          ? "shelf.partial"
          : "shelf.summary";
    post({ key, name, report, error });
  }
  return { entries, open, unread, show, post, dismiss, result };
});
