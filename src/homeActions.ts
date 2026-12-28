import { ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import { activity } from "./activity/data";
import { type Book, catalog, type Library, type ShelfBook } from "./catalog";
import { useDirectory } from "./directory";
import { useNotifications } from "./notifications";

export function useHomeActions(refresh: () => void) {
  const directory = useDirectory();
  const notices = useNotifications();
  const { t, te } = useI18n();
  const busy = ref(false);
  const membership = shallowRef<{ book: Book; library: Library }>();
  const problem = ref("");

  function inspect(item: ShelfBook) {
    location.hash = `#libraries/${item.library}/${item.id}`;
  }
  async function run(action: () => Promise<void>, reading = false) {
    if (busy.value) return;
    busy.value = true;
    problem.value = "";
    try {
      await action();
    } catch (e) {
      const key = `shelf.errors.${String(e)}`;
      const message = reading
        ? e === "cacheCleanup"
          ? "journal.cacheCleanup"
          : "journal.error"
        : te(key)
          ? key
          : "shelf.errors.io";
      problem.value = t(message);
      notices.post({ key: message, error: true });
    } finally {
      busy.value = false;
    }
  }
  function mark(book: Book, status: "finished" | "unread") {
    return run(async () => {
      try {
        await activity("status", { book: book.id, status });
        notices.post({ key: `journal.${status}`, name: book.title });
      } finally {
        // A cache cleanup error can occur after the reading status was stored.
        refresh();
      }
    }, true);
  }
  function favorite(book: Book) {
    return run(async () => {
      await catalog({ op: "favorite", books: [book.id], enabled: !book.favorite });
      refresh();
    });
  }
  function choose(id: string, book: Book) {
    return run(async () => {
      const library = (await directory.refresh()).find((item) => item.id === id);
      if (!library) throw "missing";
      membership.value = { book, library };
    });
  }
  function assign(collection: string, books: string[]) {
    return run(async () => {
      const target = membership.value?.library.collections?.find((item) => item.id === collection);
      if (!target) return;
      await catalog({ op: "assign", collection, books, enabled: true });
      membership.value = undefined;
      notices.post({
        key: "shelf.addedTo",
        params: { name: target.name },
        link: { href: `#collections/${target.id}`, label: "shelf.openCollection" },
      });
      await directory.refresh();
    });
  }
  return { busy, membership, problem, inspect, mark, favorite, choose, assign };
}
