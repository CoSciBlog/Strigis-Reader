import { defineStore } from "pinia";
import { computed, shallowRef } from "vue";
import { type Action, catalog, type Library, type Progress } from "./catalog";

// Share summaries between the shelf and navigation without loading any books.
export const useDirectory = defineStore("directory", () => {
  const libraries = shallowRef<Library[]>([]);
  const collections = computed(() => {
    const entries = libraries.value.flatMap((library) =>
      (library.collections ?? []).map((item) => ({
        ...item,
        library: library.id,
        libraryName: library.name,
      })),
    );
    // Two libraries can each have a collection with the same name.
    const counts = new Map<string, number>();
    for (const { name } of entries) counts.set(name, (counts.get(name) ?? 0) + 1);
    return entries.map((item) => ({
      ...item,
      label: counts.get(item.name) === 1 ? item.name : `${item.name} · ${item.libraryName}`,
    }));
  });
  let pending: Promise<Library[]> | undefined;
  async function refresh(reusePending = false): Promise<Library[]> {
    if (pending && reusePending) return pending;
    const request = catalog<Library[]>({ op: "list" })
      .then((rows) => {
        if (!Array.isArray(rows)) throw new Error("Invalid library list");
        if (pending === request) libraries.value = rows;
        return rows;
      })
      .finally(() => {
        if (pending === request) pending = undefined;
      });
    pending = request;
    return request;
  }

  // Owned by the application, so changing pages never restarts or loses a scan.
  let started = false;
  const updating = shallowRef<Library>();
  const stopping = shallowRef(false);
  const failures = shallowRef<string[]>([]);
  const completed = shallowRef<string>();
  async function cancelStartup() {
    if (!updating.value || stopping.value) return;
    stopping.value = true;
    try {
      await catalog({ op: "cancelStartup" });
    } catch {
      failures.value = [...failures.value, updating.value?.name ?? ""];
    }
  }
  // A single native progress/cancel channel serves scans and offline downloads.
  // Queue this work, never the picker or the transaction creating a library.
  let tail = Promise.resolve();
  function serialize(task: () => Promise<void>) {
    const next = tail.then(task);
    tail = next.catch(() => undefined);
    return next;
  }
  const waiting = shallowRef(0);
  const queuedDownload = shallowRef<{ name: string }>();
  const activeScan = shallowRef<{ library: string; download?: string }>();
  const downloadName = shallowRef<string>();
  const lastReport = shallowRef<Progress>();
  type ScanAction = Extract<
    Action,
    { op: "scan" | "refreshLibraries" | "connectNetwork" | "relink" | "cacheFiles" }
  >;
  function scan(action: ScanAction, detached: () => boolean, name = "") {
    const download = action.op === "cacheFiles" ? { name } : undefined;
    if (download) queuedDownload.value = download;
    const count = download ? 0 : action.op === "refreshLibraries" ? action.libraries.length : 1;
    waiting.value += count;
    return serialize(async () => {
      if (download) {
        if (queuedDownload.value !== download) return;
        queuedDownload.value = undefined;
      }
      waiting.value -= count;
      lastReport.value = undefined;
      downloadName.value = download?.name;
      activeScan.value = {
        library: "library" in action ? action.library : "",
        download: download?.name,
      };
      try {
        lastReport.value = await catalog<Progress>(action);
        // Keep navigation current even when no shelf is mounted.
        await refresh();
      } finally {
        // A subsequent scan replaces the detailed status. Keep a summary
        // for partial or failed jobs even if the initiating view has gone.
        const report = lastReport.value;
        if (
          (waiting.value || detached()) &&
          (!report || report.networkError || report.failed || report.denied || report.invalid)
        ) {
          const ids =
            action.op === "refreshLibraries" ? action.libraries : [activeScan.value.library];
          const names = libraries.value.filter((l) => ids.includes(l.id)).map((l) => l.name);
          failures.value = [...failures.value, ...(names.length ? names : [""])];
        }
        activeScan.value = undefined;
      }
    });
  }
  async function startup() {
    if (started) return;
    started = true;
    await serialize(runStartup);
  }
  async function runStartup() {
    try {
      const rows = await refresh(true);
      for (const library of rows) {
        if (!library.hasSources || library.refreshOnStart === 0) continue;
        updating.value = library;
        try {
          const report = await catalog<Progress>({
            op: "scan",
            library: library.id,
            mode: "startup",
          });
          if (report.cancelled) stopping.value = true;
          if (report.networkError || report.failed || report.denied || report.invalid) {
            failures.value = [...failures.value, library.name];
          }
        } catch {
          failures.value = [...failures.value, library.name];
        }
        // Interrupted scans can also have committed new books.
        completed.value = library.id;
        try {
          await refresh();
        } catch {
          if (!failures.value.includes(library.name))
            failures.value = [...failures.value, library.name];
        }
        if (stopping.value) break;
      }
    } catch {
      failures.value = [...failures.value, ""];
    } finally {
      updating.value = undefined;
      stopping.value = false;
    }
  }
  return {
    libraries,
    collections,
    refresh,
    startup,
    cancelStartup,
    scan,
    activeScan,
    queuedDownload,
    downloadName,
    lastReport,
    waiting,
    updating,
    stopping,
    failures,
    completed,
  };
});
