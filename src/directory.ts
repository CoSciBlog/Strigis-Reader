import { defineStore } from "pinia";
import { computed, shallowRef } from "vue";
import { catalog, type Library } from "./catalog";

// Share summaries between the shelf and navigation without loading any books.
export const useDirectory = defineStore("directory", () => {
  const libraries = shallowRef<Library[]>([]);
  const collections = computed(() =>
    libraries.value.flatMap((library) =>
      (library.collections ?? []).map((item) => ({
        ...item,
        library: library.id,
        libraryName: library.name,
      })),
    ),
  );
  let pending: Promise<Library[]> | undefined;
  async function refresh(reusePending = false): Promise<Library[]> {
    if (pending && reusePending) return pending;
    const request = catalog<Library[]>({ op: "list" })
      .then((rows) => {
        if (pending === request) libraries.value = rows;
        return rows;
      })
      .finally(() => {
        if (pending === request) pending = undefined;
      });
    pending = request;
    return request;
  }
  return { libraries, collections, refresh };
});
