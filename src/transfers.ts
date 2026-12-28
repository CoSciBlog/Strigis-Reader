import { computed, ref, shallowRef } from "vue";
import {
  type Book,
  catalog,
  type DownloadFile,
  type DownloadPolicy,
  type NetworkKind,
  networkState,
  type OfflineState,
  type Progress,
} from "./catalog";

type JobState = "queued" | "running" | "paused" | "failed" | "cancelled" | "wifi";
interface Job {
  id: number;
  name: string;
  library: string;
  files: DownloadFile[];
  bytes: number;
  state: JobState;
  error?: string;
}
interface Runner {
  run: (job: Job, begin: () => void) => Promise<Progress | undefined>;
  active: () => boolean;
  idle: () => boolean;
  refreshAll: () => Promise<void>;
}

export function following(books: Book[], id: string, count: number) {
  const current = books.find((b) => b.id === id);
  if (!current?.series || !current.number || !count) return [];
  const order = (b: Book) => Number(String(b.number).replace(",", "."));
  const seen = new Set<number>();
  return books
    .filter(
      (b) => b.series === current.series && Number.isFinite(order(b)) && order(b) > order(current),
    )
    .sort((a, b) => order(a) - order(b))
    .filter((b) => {
      if (seen.has(order(b))) return false;
      seen.add(order(b));
      return true;
    })
    .slice(0, count)
    .flatMap((b) => {
      const file = b.files.find((f) => f.id === b.preferred);
      return file && networkState(file) === "remote"
        ? [{ book: b.id, file: file.id, size: file.size }]
        : [];
    });
}

export function createTransfers(runner: Runner) {
  const offline = shallowRef<OfflineState>();
  const network = ref<NetworkKind>();
  const jobs = ref<Job[]>([]);
  const live = shallowRef<Progress>();
  const rate = ref(0);
  const issue = ref("");
  const currentJob = computed(() => jobs.value.find((j) => j.state === "running"));
  const queuedDownload = computed(() =>
    jobs.value.find((j) => j.state === "queued" || j.state === "wifi"),
  );
  let serial = 0,
    pumping = false,
    checking = false,
    started = false;
  let lastClean = 0;
  const scheduleKey = "strigis.lastLibraryRefresh";
  function apply(data: OfflineState) {
    if (!data?.policy) return;
    issue.value = "";
    offline.value = data;
    network.value = data.network;
  }
  const requested = computed(
    () =>
      new Set(
        jobs.value
          .filter((j) => j.state !== "cancelled" && j.state !== "failed")
          .flatMap((j) => j.files.map((f) => f.file)),
      ),
  );
  function pending(file: string) {
    return requested.value.has(file);
  }
  function enqueueBook(library: string, item: Book) {
    const size = item.files.find((f) => f.id === item.preferred)?.size;
    enqueue(library, item.title, [{ book: item.id, file: item.preferred, size }]);
  }
  function enqueue(library: string, name: string, files: DownloadFile[], bytes?: number) {
    const unique = new Map(files.map((f) => [f.file, f]));
    for (const job of jobs.value)
      if (job.state !== "cancelled" && job.state !== "failed")
        for (const f of job.files) unique.delete(f.file);
    if (!unique.size) return;
    const items = [...unique.values()];
    const total =
      bytes !== undefined && items.length === files.length
        ? bytes
        : items.every((f) => Number(f.size) > 0)
          ? items.reduce((sum, f) => sum + (f.size ?? 0), 0)
          : 0;
    jobs.value.push({ id: ++serial, library, name, files: items, bytes: total, state: "queued" });
    void pump();
  }
  async function pump() {
    if (pumping) return;
    pumping = true;
    try {
      while (true) {
        const job = jobs.value.find((j) => j.state === "queued" || j.state === "wifi");
        if (!job) break;
        if (offline.value?.policy.wifi && network.value !== "wifi") {
          job.state = "wifi";
          break;
        }
        // Keep the queued state while the common scan channel is occupied.
        let start = 0,
          polling = false;
        const timer = window.setInterval(async () => {
          if (!runner.active() || polling) return;
          polling = true;
          try {
            const data = await catalog<Progress>({ op: "status" });
            if (currentJob.value?.id !== job.id || !data?.downloadTotal) return;
            live.value = data;
            rate.value = ((data.received ?? 0) * 1000) / Math.max(1, performance.now() - start);
          } catch {
            issue.value = "io";
          } finally {
            polling = false;
          }
        }, 500);
        try {
          const report = await runner.run(job, () => {
            job.state = "running";
            start = performance.now();
          });
          if ((job.state as JobState) !== "running") continue;
          if (report?.networkError === "wifiOnly") {
            job.state = "wifi";
            network.value = undefined;
            break;
          }
          if (report?.failed && !report.cancelled) {
            job.state = "failed";
            job.error = report.networkError ?? "io";
          } else jobs.value = jobs.value.filter((j) => j.id !== job.id);
        } catch (e) {
          job.state = "failed";
          job.error = String(e);
        } finally {
          window.clearInterval(timer);
          live.value = undefined;
          rate.value = 0;
        }
      }
    } finally {
      pumping = false;
    }
  }
  async function control(id: number, action: "pause" | "resume" | "cancel") {
    const job = jobs.value.find((j) => j.id === id);
    if (!job) return;
    const running = job.state === "running";
    if (action === "resume") {
      job.state = "queued";
      job.error = undefined;
      void pump();
      return;
    }
    job.state = action === "pause" ? "paused" : "cancelled";
    if (running) {
      try {
        await catalog({ op: "cancel" });
      } catch {
        issue.value = "io";
        job.state = "running";
        return;
      }
    }
    if (action === "cancel") jobs.value = jobs.value.filter((j) => j.id !== id);
    void pump();
  }
  async function fill() {
    if (!offline.value?.pins.length) return;
    try {
      const list = await catalog<(DownloadFile & { library: string })[]>({ op: "offlinePlan" });
      const groups = new Map<string, DownloadFile[]>();
      const failed = new Set(
        jobs.value.filter((j) => j.state === "failed").flatMap((j) => j.files.map((f) => f.file)),
      );
      for (const row of list) {
        if (failed.has(row.file)) continue;
        const files = groups.get(row.library) ?? [];
        files.push(row);
        groups.set(row.library, files);
      }
      for (const [library, files] of groups) {
        if (files.length) enqueue(library, "", files);
      }
    } catch {
      issue.value = "io";
    }
  }
  async function applyPins(state: OfflineState, added: boolean) {
    apply(state);
    if (added) await fill();
  }
  async function pin(source: string, folder: string, enabled: boolean) {
    const state = await catalog<OfflineState>({ op: "offlinePin", source, folder, enabled });
    await applyPins(state, enabled);
  }
  async function preload(library: string, book: string) {
    try {
      if (!offline.value) await inspectOffline();
      const count = offline.value?.policy.ahead;
      if (!count) return;
      const result = await catalog<{ items: Book[] }>({ op: "books", library });
      enqueue(library, "", following(result.items, book, count));
    } catch {
      issue.value = "io";
    }
  }
  async function inspectOffline() {
    apply(await catalog<OfflineState>({ op: "offlineState" }));
  }
  async function cleanup() {
    apply(await catalog<OfflineState>({ op: "cleanOffline" }));
    lastClean = Date.now();
  }
  async function savePolicy(policy: DownloadPolicy) {
    if (offline.value?.policy.interval !== policy.interval)
      localStorage.setItem(scheduleKey, String(Date.now()));
    apply(await catalog<OfflineState>({ op: "saveOffline", policy }));
    lastClean = 0;
    await tick();
  }
  async function tick() {
    if (checking || !offline.value || document.hidden) return;
    checking = true;
    try {
      network.value = await catalog<NetworkKind>({ op: "networkKind" });
      void pump();
      if (!runner.idle() || currentJob.value) return;
      const p = offline.value.policy;
      if (Date.now() - lastClean > 3600000 && (p.days || Object.values(p.limits).some(Boolean)))
        await cleanup();
      if (
        p.interval &&
        Date.now() - Number(localStorage.getItem(scheduleKey)) >= p.interval * 60000
      ) {
        await runner.refreshAll();
        localStorage.setItem(scheduleKey, String(Date.now()));
      }
    } catch (e) {
      issue.value = String(e);
    } finally {
      checking = false;
    }
  }
  async function start() {
    if (started) return;
    started = true;
    try {
      await inspectOffline();
      await fill();
      await tick();
    } catch {
      issue.value = "io";
    }
    window.setInterval(tick, 15000);
    window.addEventListener("online", tick);
    window.addEventListener("offline", tick);
    document.addEventListener("visibilitychange", tick);
  }
  return {
    start,
    enqueue,
    enqueueBook,
    control,
    jobs,
    currentJob,
    queuedDownload,
    pending,
    live,
    rate,
    offline,
    network,
    issue,
    fill,
    pin,
    applyPins,
    preload,
    savePolicy,
    inspectOffline,
    cleanup,
  };
}
