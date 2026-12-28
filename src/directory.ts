import { defineStore } from "pinia";
import { computed, shallowRef, watch } from "vue";
import { type Action, catalog, type Library, type Progress } from "./catalog";
import { messages } from "./messages";
import { useNotifications } from "./notifications";
import { createTransfers } from "./transfers";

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
  const notices = useNotifications();
  const liveScan = shallowRef<Progress>();
  function incomplete(name?: string, reason?: unknown) {
    const code = reason instanceof Error ? reason.message : reason;
    const detailKey =
      typeof code === "string" && Object.hasOwn(messages.en.shelf.errors, code)
        ? `shelf.errors.${code}`
        : undefined;
    notices.post({ key: "shelf.incomplete", name, detailKey, error: true });
  }
  const completed = shallowRef<string>();
  async function cancelStartup() {
    if (!updating.value || stopping.value) return;
    stopping.value = true;
    try {
      await catalog({ op: "cancelStartup" });
    } catch {
      stopping.value = false;
      incomplete(updating.value?.name);
    }
  }
  // A single native progress/cancel channel serves scans and offline downloads.
  // Queue this work, never the picker or the transaction creating a library.
  let tail = Promise.resolve();
  function serialize<T>(task: () => Promise<T>) {
    const next = tail.then(task);
    tail = next.then(
      () => undefined,
      () => undefined,
    );
    return next;
  }
  const waiting = shallowRef(0);

  const activeScan = shallowRef<{ library: string; download?: string }>();
  const scanPending = computed(() => !!(updating.value || activeScan.value || waiting.value));
  const downloadName = shallowRef<string>();
  const lastReport = shallowRef<Progress>();
  type ScanAction = Extract<
    Action,
    { op: "scan" | "refreshLibraries" | "connectNetwork" | "relink" | "cacheFiles" }
  >;
  // A webview reload can leave a manual native job without its original promise.
  let finishRecovery: (() => void) | undefined;
  async function recover() {
    if (scanPending.value) return;
    const status = await catalog<Progress>({ op: "status" });
    if (!status?.busy || status.startup || scanPending.value) return;
    // Reserve the shared scanner until polling observes the native job finish.
    const recovered = new Promise<void>((resolve) => {
      finishRecovery = resolve;
    });
    void serialize(() => recovered);
    activeScan.value = { library: "" };
    liveScan.value = status;
  }
  // Transfers sample this same native channel for rate and ETA. Poll only
  // non-download work here, even when the library page is unmounted.
  const scanTarget = computed(
    () =>
      updating.value ?? (activeScan.value?.download === undefined ? activeScan.value : undefined),
  );
  watch(
    scanTarget,
    (target, _, cleanup) => {
      liveScan.value = undefined;
      if (!target) return;
      let pending = false,
        warned = false;
      const poll = window.setInterval(async () => {
        if (pending) return;
        pending = true;
        try {
          const status = await catalog<Progress>({ op: "status" });
          if (scanTarget.value !== target || !status) return;
          if (status.busy) liveScan.value = status;
          else if (finishRecovery) {
            finishRecovery();
            finishRecovery = undefined;
            lastReport.value = status;
            notices.result(status);
            activeScan.value = undefined;
            await refresh().catch(() => incomplete());
          }
        } catch {
          if (scanTarget.value === target && !warned) {
            notices.post({ key: "shelf.errors.io", error: true });
            warned = true;
            if (finishRecovery) {
              finishRecovery();
              finishRecovery = undefined;
              activeScan.value = undefined;
            }
          }
        } finally {
          pending = false;
        }
      }, 350);
      cleanup(() => window.clearInterval(poll));
    },
    { flush: "sync" },
  );

  function scan(
    action: ScanAction,
    name = "",
    begin?: () => boolean,
  ): Promise<Progress | undefined> {
    const download = action.op === "cacheFiles";
    const count = download ? 0 : action.op === "refreshLibraries" ? action.libraries.length : 1;
    waiting.value += count;
    return serialize(async () => {
      waiting.value -= count;
      if (begin && !begin()) return;
      lastReport.value = undefined;
      downloadName.value = download ? name : undefined;
      const library = "library" in action ? action.library : "";
      const label = () => name || libraries.value.find((l) => l.id === library)?.name;
      activeScan.value = { library, download: downloadName.value };
      const job = transfers.currentJob.value;
      try {
        const report = await catalog<Progress>(action);
        lastReport.value = report;
        if (report && job?.state !== "paused" && report.networkError !== "wifiOnly") {
          notices.result(report, label());
        }
        await refresh();
        if (!download && !report?.cancelled) void transfers.fill();
        return report;
      } catch (reason) {
        if (!download) incomplete(label(), reason);
        else
          notices.post({
            key: "inbox.downloadError",
            name: label(),
            error: true,
            link: { href: "#settings/storage", label: "transfer.title" },
          });
        throw reason;
      } finally {
        activeScan.value = undefined;
      }
    });
  }
  const transfers = createTransfers({
    run(job, begin) {
      return scan({ op: "cacheFiles", library: job.library, files: job.files }, job.name, () => {
        if (job.state !== "queued" && job.state !== "wifi") return false;
        begin();
        return true;
      });
    },
    active: () => activeScan.value?.download !== undefined,
    idle: () => !scanPending.value,
    async refreshAll() {
      const ids = libraries.value.filter((l) => l.hasSources).map((l) => l.id);
      if (ids.length) await scan({ op: "refreshLibraries", libraries: ids });
    },
  });
  async function startup() {
    if (started) return;
    started = true;
    await serialize(runStartup);
    await transfers.start();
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
          notices.result(report, library.name);
        } catch (reason) {
          incomplete(library.name, reason);
        }
        // Interrupted scans can also have committed new books.
        completed.value = library.id;
        try {
          await refresh();
        } catch {
          incomplete(library.name);
        }
        if (stopping.value) break;
      }
    } catch {
      incomplete();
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
    recover,
    activeScan,
    scanPending,
    ...transfers,
    downloadName,
    lastReport,
    waiting,
    updating,
    stopping,
    liveScan,
    completed,
  };
});
