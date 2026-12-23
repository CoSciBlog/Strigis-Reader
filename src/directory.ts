import { defineStore } from "pinia";
import { computed, shallowRef } from "vue";
import { catalog, type Library, type Progress } from "./catalog";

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
  async function startup() {
    if (started) return;
    started = true;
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
    updating,
    stopping,
    failures,
    completed,
  };
});
