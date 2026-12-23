<script setup lang="ts">
import {
  ArrowDownWideNarrow,
  ArrowUp,
  BookCheck,
  BookOpen,
  Check,
  ChevronLeft,
  ChevronRight,
  Cloud,
  Download,
  Folder,
  FolderOpen,
  FolderTree,
  GalleryHorizontal,
  Heart,
  HeartOff,
  Image as ImageIcon,
  Info,
  LayoutGrid,
  List,
  ListFilter,
  Pencil,
  Plus,
  Radio,
  RotateCcw,
  Rows3,
  Search,
  X,
} from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import ActionMenu from "./ActionMenu.vue";
import BookProgress from "./activity/BookProgress.vue";
import { activity } from "./activity/data";
import BookCover from "./BookCover.vue";
import CollectionOverview from "./CollectionOverview.vue";
import {
  type Action,
  type Book,
  catalog,
  type FolderRoot,
  fields,
  folders,
  formats,
  type Metadata,
  missing,
  type Named,
  networkState,
  type Progress,
  type Results,
  selectBooks,
} from "./catalog";
import DownloadNotice from "./DownloadNotice.vue";
import { useDirectory } from "./directory";
import { type FolderItem, folderBooks, folderLevel } from "./folders";
import { megabyteLabel } from "./format";
import LibraryOverview from "./LibraryOverview.vue";
import { lazyView } from "./lazyView";
import MembershipDialog, { type MembershipTarget } from "./MembershipDialog.vue";
import { type FolderDownload, folderDownloads } from "./offline";
import { useCloud } from "./sync/cloud";

const ReaderView = lazyView(() => import("./reader/ReaderView.vue"));

const props = defineProps<{ area: string }>();
const emit = defineEmits<{ refreshRecent: [] }>();
const sorts = ["title", "added", "author", "series"];
const views = { grid: LayoutGrid, gallery: GalleryHorizontal, compact: List, detailed: Rows3 };
const native = isTauri();
const cloud = useCloud();
const { t, locale, te } = useI18n();
const [, requested, targetBook, routeAction, targetFile] = location.hash
  .replace(/^#\/?/, "")
  .split("/");
const inCollections = props.area === "collections";
const overview = (props.area === "libraries" || inCollections) && !requested;
const directory = useDirectory();
const collection = computed(() =>
  inCollections ? directory.collections.find((c) => c.id === requested) : undefined,
);
const membership = shallowRef<MembershipTarget>();
const owner = ref("");
const updatedCollection = ref<Named>();
const loaded = ref(false);
const libraries = computed(() => directory.libraries);
const editing = ref<Named & { label?: string }>();
const library = ref("");
const current = computed(() => libraries.value.find((item) => item.id === library.value));
const collections = computed(() => current.value?.collections ?? []);
const books = shallowRef<Book[]>([]);
const selected = ref<string[]>([]);
const assign = ref("");
const reading = shallowRef<{ book: Book; file: string }>();
const marked = ref<{ id: string; status: "finished" | "unread" }>();
let markTimer: number | undefined;
const readerRevision = ref(0);
const preferred = computed(() =>
  book.value?.files.find((file) => file.id === book.value?.preferred),
);
const details = ref<HTMLDialogElement>();
const focused = ref("");
const book = computed(() => books.value.find((b) => b.id === focused.value));
const metadata = ref<Metadata>();
const facts = ref<Metadata>();
const extraFields = [
  "description",
  "language",
  "publisher",
  "date",
  "identifier",
  "genres",
  "custom",
] as const;
const edit = ref(false);
const modal = ref<HTMLDialogElement>();
const intent = ref<"collection" | "remove" | "editCollection" | "deleteCollection">("collection");
const editingName = computed(
  () => intent.value === "collection" || intent.value === "editCollection",
);
const backLabel = computed(() => t(inCollections ? "shelf.allCollections" : "shelf.overview"));
const name = ref("");
const filters = reactive({
  search: "",
  format: "",
  folder: "",
  collection: "",
  sort: "title",
  favorite: props.area === "favorites",
  lost: false,
  series: "",
  tag: "",
});
const view = ref<keyof typeof views>("grid");
const coverLayout = computed(() => view.value === "grid" || view.value === "gallery");
const roots = shallowRef<FolderRoot[]>([]);
const byFolder = ref(false);
const path = ref<string[]>([]);
const trail = ref<HTMLElement>();
const more = ref(false);
const working = ref(false);
const busy = computed(
  () => working.value || !!directory.updating || !!directory.activeScan || directory.waiting > 0,
);
const problem = ref("");
const progress = ref<Progress>();
const page = ref(0);
const count = 24;
let timer: number | undefined;
let disposed = false;
let loadTicket = 0;
let initialShelfChanged = false;
const filtered = computed(() => selectBooks(books.value, filters, locale.value));
const level = computed(() =>
  byFolder.value
    ? folderLevel(
        roots.value,
        filtered.value,
        path.value,
        locale.value,
        Boolean(hasFilters.value || filters.search.trim()),
        t("shelf.unnamedFolder"),
      )
    : undefined,
);
const matched = computed(() => level.value?.direct ?? filtered.value);
const children = computed(() => level.value?.folders ?? []);
const entries = computed(() => children.value.length + matched.value.length);
const start = computed(() => page.value * count);
const visibleFolders = computed(() => children.value.slice(start.value, start.value + count));
const visible = computed(() => {
  const first = start.value - children.value.length;
  return matched.value.slice(Math.max(first, 0), Math.max(first + count, 0));
});
const unique = (values: string[]) =>
  [...new Set(values.filter(Boolean))].sort(
    new Intl.Collator(locale.value, { numeric: true }).compare,
  );
const options = computed(() => ({
  folder: inCollections ? [] : unique(books.value.flatMap(folders)),
  format: unique(books.value.flatMap((b) => b.files.map((f) => f.format))),
  series: unique(books.value.map((b) => b.series)),
  tag: unique(books.value.flatMap((b) => b.tags)),
}));
const activeFilters = computed(() => {
  const chips = [];
  for (const key of ["format", "folder", "tag", "series", "collection"] as const) {
    const value = filters[key];
    if (value)
      chips.push({
        key,
        label:
          key === "collection"
            ? (collections.value.find((c) => c.id === value)?.name ?? t("collections"))
            : value,
        remove: () => {
          filters[key] = "";
        },
      });
  }
  if (filters.favorite && props.area !== "favorites")
    chips.push({
      key: "favorite",
      label: t("favorites"),
      remove: () => {
        filters.favorite = false;
      },
    });
  if (filters.lost)
    chips.push({
      key: "lost",
      label: t("shelf.lost"),
      remove: () => {
        filters.lost = false;
      },
    });
  return chips;
});
const hasFilters = computed(() => activeFilters.value.length > 0);
const stats = [
  "visited",
  "added",
  "reloaded",
  "unchanged",
  "duplicates",
  "missing",
  "invalid",
  "unsupported",
  "denied",
  "failed",
  "artwork",
] as const;
function clear() {
  Object.assign(filters, {
    search: "",
    format: "",
    folder: "",
    collection: "",
    favorite: props.area === "favorites",
    lost: false,
    series: "",
    tag: "",
  });
}
function navigate(next: string[]) {
  path.value = next;
  page.value = 0;
  selected.value = [];
}
async function openFolder(next: string[]) {
  navigate(next);
  await nextTick();
  trail.value?.focus({ preventScroll: true });
  trail.value?.scrollIntoView({ block: "nearest" });
}
const plans = computed(() => folderDownloads(books.value, path.value));
const confirmDownload = ref<HTMLDialogElement>();
const folderPlan = shallowRef<{ name: string; plan: FolderDownload }>();
function downloadBook(item: Book) {
  const size = item.files.find((f) => f.id === item.preferred)?.size;
  directory.enqueue(library.value, item.title, [{ book: item.id, file: item.preferred, size }]);
}
function pinAction([source, ...parts]: string[]) {
  if (!source || !current.value?.network?.some((n) => n.id === source)) return [];
  const folder = parts.length ? `${parts.join("/")}/` : "";
  const pinned = directory.offline?.pins.some((p) => p.source === source && p.folder === folder);
  return [
    {
      icon: pinned ? Check : Download,
      label: pinned ? "transfer.unpin" : "transfer.pin",
      description: "transfer.pinHint",
      run: () => directory.pin(source, folder, !pinned).catch(error),
    },
  ];
}
function folderActions(dir: FolderItem) {
  const next = [...path.value, dir.key];
  const plan = plans.value.get(dir.key);
  return [
    { icon: FolderOpen, label: "shelf.openFolder", run: () => openFolder(next) },
    ...(plan
      ? [
          {
            icon: Download,
            label: "shelf.downloadFolder",

            run: async () => {
              folderPlan.value = { name: dir.name, plan };
              await nextTick();
              confirmDownload.value?.showModal();
            },
          },
        ]
      : []),
    ...pinAction(next),
    {
      icon: Plus,
      label: "shelf.assignFolder",
      disabled: busy.value || !dir.count,
      run: () => {
        problem.value = "";
        updatedCollection.value = undefined;
        membership.value = { folder: dir.name, books: folderBooks(books.value, next) };
      },
    },
  ];
}
function toggleFolders() {
  byFolder.value = !byFolder.value;
  filters.folder = "";
  const root = roots.value.length === 1 ? roots.value[0] : undefined;
  navigate(byFolder.value && props.area === "libraries" && root ? [root.id] : []);
}
watch(filters, () => {
  page.value = 0;
  selected.value = [];
});
function chooseCollection(item: Book, event?: Event) {
  event?.preventDefault();
  if (busy.value) return;
  updatedCollection.value = undefined;
  problem.value = "";
  membership.value = { book: item };
}
function addBooks(target: Named & { library: string }) {
  library.value = target.library;
  problem.value = "";
  updatedCollection.value = undefined;
  membership.value = { collection: target };
}
async function show(action: typeof intent.value, item?: Named) {
  if (action === "collection") owner.value = libraries.value[0]?.id ?? "";
  editing.value = item;
  problem.value = "";
  intent.value = action;
  name.value = item?.name ?? "";
  await nextTick();
  modal.value?.showModal();
}
function error(e: unknown) {
  const key = `shelf.errors.${String(e)}`;
  problem.value = t(te(key) ? key : "shelf.errors.io");
}
async function load(id = library.value, reusePending = false): Promise<void> {
  const ticket = ++loadTicket;
  const data = await directory.refresh(reusePending);
  if (disposed || ticket !== loadTicket) return;
  if (overview) {
    loaded.value = true;
    return;
  }
  const next = inCollections
    ? (collection.value?.library ?? "")
    : (data.find((l) => l.id === id)?.id ??
      (props.area === "libraries" ? "" : (data[0]?.id ?? "")));
  if (next !== library.value) {
    clear();
    navigate([]);
    progress.value = undefined;
    selected.value = [];
    assign.value = "";
    updatedCollection.value = undefined;
  }
  library.value = next;
  initialShelfChanged = false;
  const results: Results = !next
    ? { items: [] }
    : collection.value
      ? {
          items: await catalog<Book[]>({
            op: "collectionBooks",
            library: next,
            id: collection.value.id,
          }),
        }
      : await catalog<Results>({ op: "books", library: next });
  if (disposed || ticket !== loadTicket) return;
  // A startup scan may have committed while the first query was in flight.
  if (initialShelfChanged) return load(next, true);
  roots.value = results.roots ?? [];
  if (path.value.length && !roots.value.some((root) => root.id === path.value[0])) navigate([]);
  books.value = results.items;
  loaded.value = true;
  if (!collections.value.some((c) => c.id === assign.value))
    assign.value = collection.value?.id ?? collections.value[0]?.id ?? "";
  page.value = Math.min(page.value, Math.max(0, Math.ceil(entries.value / count) - 1));
}
async function librarySaved(scanId?: string | string[]) {
  problem.value = "";
  try {
    void load().catch(error);
    if (!scanId) return;
    await directory.scan(
      Array.isArray(scanId)
        ? { op: "refreshLibraries", libraries: scanId }
        : { op: "scan", library: scanId, mode: "refresh" },
      () => disposed,
    );
  } catch (e) {
    error(e);
  }
}
watch(
  () => directory.activeScan,
  (scan) => {
    stop();
    if (scan) {
      if (overview) library.value = scan.library;
      progress.value = undefined;
      follow();
    } else {
      progress.value = directory.lastReport;
      if (!overview) void refreshBook();
      emit("refreshRecent");
    }
  },
  { flush: "sync" },
);
async function run(action: Action) {
  if (busy.value) return;
  working.value = true;
  problem.value = "";
  const scanning =
    action.op === "refreshLibraries" ||
    action.op === "scan" ||
    action.op === "relink" ||
    action.op === "connectNetwork";
  try {
    if (scanning) {
      await directory.scan(action, () => disposed);
      return;
    }
    await catalog(action);
    if (action.op === "disconnectNetwork" || action.op === "remove") progress.value = undefined;
    await load();
    if (action.op === "remove" || action.op === "disconnectNetwork") emit("refreshRecent");
    if (action.op === "save" || action.op === "reset" || action.op === "prefer") {
      edit.value = false;
      await readDetails(action.book);
      details.value?.scrollTo(0, 0);
    }
    if (action.op === "assign" || action.op === "favorite") selected.value = [];
    if (action.op === "assign") {
      membership.value = undefined;
      updatedCollection.value =
        action.enabled && action.collection !== collection.value?.id
          ? collections.value.find((c) => c.id === action.collection)
          : undefined;
    }
    modal.value?.close();
  } catch (e) {
    error(e);
  } finally {
    working.value = false;
  }
}
function confirm() {
  switch (intent.value) {
    case "remove":
      if (editing.value) return run({ op: "remove", library: editing.value.id });
      return;
    case "collection":
      return run({ op: "collection", library: owner.value, name: name.value });
    case "editCollection":
      if (editing.value)
        return run({ op: "renameCollection", id: editing.value.id, name: name.value });
      return;
    case "deleteCollection":
      if (editing.value) return run({ op: "deleteCollection", id: editing.value.id });
  }
}
function stop() {
  window.clearInterval(timer);
  timer = undefined;
}
function follow(resume = false) {
  stop();
  let checking = false;
  const poll = window.setInterval(async () => {
    if (checking) return;
    checking = true;
    try {
      const status = await catalog<Progress>({ op: "status" });
      if (timer !== poll) return;
      progress.value = status;
      if (resume && !status.busy) {
        stop();
        working.value = false;
        await load().catch(error);
      }
    } catch (e) {
      if (timer === poll) error(e);
    } finally {
      checking = false;
    }
  }, 350);
  timer = poll;
}
function openBook(item: Book, file = item.preferred, returnToInfo = false) {
  const edition = item.files.find((entry) => entry.id === file);
  if (!edition || missing(edition)) {
    inspect(item);
    return;
  }
  problem.value = "";
  focused.value = returnToInfo ? item.id : "";
  reading.value = { book: item, file };
  void directory.preload(library.value, item.id);
  details.value?.close();
}
function exitReader() {
  reading.value = undefined;
  if (book.value) details.value?.showModal();
  else emit("refreshRecent");
  void refreshBook();
  void cloud.trigger("onClose");
}
function closeInfo() {
  if (reading.value) return;
  focused.value = "";
  emit("refreshRecent");
}
function inspect(item: Book) {
  focused.value = item.id;
  problem.value = "";
  edit.value = false;
  facts.value = undefined;
  details.value?.showModal();
  details.value?.scrollTo(0, 0);
  readDetails(item.id);
}
async function readDetails(id: string) {
  try {
    const data = await catalog<Metadata>({ op: "details", book: id });
    if (focused.value === id) facts.value = data;
  } catch (e) {
    error(e);
  }
}
function editBook() {
  if (!facts.value) return;
  metadata.value = { ...facts.value };
  edit.value = true;
  details.value?.scrollTo(0, 0);
}
function switchLibrary(event: Event) {
  problem.value = "";
  working.value = true;
  load((event.target as HTMLSelectElement).value)
    .catch(error)
    .finally(() => {
      working.value = false;
    });
}
async function refreshBook() {
  const id = focused.value;
  try {
    await load();
    if (focused.value === id && book.value && !edit.value) await readDetails(id);
  } catch (e) {
    error(e);
  }
}
async function markBook(item: Book, status: "finished" | "unread") {
  if (busy.value) return;
  working.value = true;
  problem.value = "";
  marked.value = undefined;
  window.clearTimeout(markTimer);
  try {
    await activity("status", { book: item.id, status });
    books.value = books.value.map((b) => (b.id === item.id ? { ...b, status, progress: null } : b));
    marked.value = { id: item.id, status };
    markTimer = window.setTimeout(() => {
      marked.value = undefined;
    }, 3000);
  } catch (e) {
    problem.value = t(e === "cacheCleanup" ? "journal.cacheCleanup" : "journal.error");
  } finally {
    emit("refreshRecent");
    if (status === "finished" && current.value?.evictFinished) await load().catch(error);
    working.value = false;
  }
}
function readingLabel(item: Book) {
  if (item.status === "finished") return t("journal.finished");
  if (item.progress == null) return "";
  return item.progress.toLocaleString(locale.value, { style: "percent" });
}
function bookActions(item: Book) {
  const disabled = busy.value;
  const file = item.files.find((f) => f.id === item.preferred);
  const state = file && networkState(file);
  return [
    { icon: Info, label: "shelf.bookInfo", run: () => inspect(item) },
    ...(state
      ? [
          {
            icon: state === "cached" ? Check : Download,
            label: state === "cached" ? "shelf.cached" : "shelf.downloadBook",
            disabled: state === "cached" || directory.pending(item.preferred),
            run: () => downloadBook(item),
          },
        ]
      : []),
    { icon: BookCheck, label: "shelf.markRead", disabled, run: () => markBook(item, "finished") },
    { icon: BookOpen, label: "shelf.markUnread", disabled, run: () => markBook(item, "unread") },
    {
      icon: Plus,
      label: "shelf.assign",
      disabled,
      divider: true,
      run: () => chooseCollection(item),
    },
    {
      icon: item.favorite ? HeartOff : Heart,
      label: item.favorite ? "shelf.unstar" : "shelf.star",
      disabled,
      run: () => run({ op: "favorite", books: [item.id], enabled: !item.favorite }),
    },
  ];
}
function availability(item: Book) {
  const file = item.files.find((f) => f.id === item.preferred);
  const state = file && networkState(file);
  if (!state) return "";
  return t(state === "cached" ? "shelf.cached" : "shelf.networkLocation");
}
async function openDirect() {
  if (props.area !== "libraries" || routeAction !== "read" || !targetBook || !requested)
    return false;
  const item = await catalog<Book | null>({
    op: "readTarget",
    library: requested,
    book: targetBook,
  });
  if (disposed || !item) return false;
  const file = targetFile ?? item.preferred;
  const edition = item.files.find((f) => f.id === file);
  if (!edition || missing(edition)) return false;
  // Defer all shelf rows, paths, sorting and artwork until the reader closes.
  library.value = requested;
  books.value = [item];
  openBook(item, file, !!targetFile);
  return true;
}
onMounted(async () => {
  if (!native) return;
  try {
    const direct = await openDirect();
    if (disposed) return;
    if (!direct) {
      await load(requested, true);
      if (disposed) return;
      const item = books.value.find((b) => b.id === targetBook);
      if (item) {
        if (routeAction === "read") openBook(item, targetFile, !!targetFile);
        else inspect(item);
      }
    }
    const status = await catalog<Progress>({ op: "status" });
    if (disposed) return;
    if (directory.activeScan) {
      if (overview) library.value = directory.activeScan.library;
      if (status.busy && !status.startup) progress.value = status;
      follow();
    } else if (status.busy && !status.startup) {
      working.value = true;
      progress.value = status;
      follow(true);
    }
  } catch (e) {
    error(e);
  }
});
watch(
  () => directory.completed,
  (id) => {
    if (overview || !id || id !== library.value) return;
    if (loaded.value) void load(id, true).catch(error);
    else if (!reading.value) initialShelfChanged = true;
  },
);
onUnmounted(() => {
  disposed = true;
  stop();
  window.clearTimeout(markTimer);
});
</script>
<template>
  <div class="catalog">
    <p v-if="!native" class="panel notice">{{ t("shelf.preview") }}</p>
    <template v-else>
      <p v-if="problem" role="alert" class="warning">{{ problem }}</p>
      <p v-if="directory.waiting" role="status" class="panel notice">
        {{ t("shelf.queuedScans", directory.waiting) }}
      </p>
      <DownloadNotice
        v-if="!focused"
        :report="progress"
        @close="progress = undefined"
        @error="error"
      />
      <div v-if="progress && !progress.downloadTotal" class="panel notice" role="status">
        <div class="tools">
          <strong v-if="overview && current">{{ current.name }}</strong>
          <strong>{{
            t(
              progress.busy
                ? "shelf.scanning"
                : progress.cancelled
                  ? "shelf.stopped"
                  : progress.failed || progress.denied || progress.networkError
                    ? "shelf.partial"
                    : "shelf.summary",
            )
          }}</strong>
          <template v-for="key in stats" :key="key"
            ><span v-if="progress[key] || key === 'visited'">{{
              t(`shelf.stats.${key}`, { n: progress[key].toLocaleString(locale) })
            }}</span></template
          >
          <button
            type="button"
            class="chip"
            v-if="progress.busy"
            @click="catalog({ op: 'cancel' }).catch(error)"
          >
            {{ t("cancel") }}
          </button>
          <button
            type="button"
            v-else
            class="chip"
            :aria-label="t('close')"
            @click="progress = undefined"
          >
            <X />
          </button>
        </div>
        <p v-if="progress.denied">{{ t("shelf.errors.permission") }}</p>
        <p v-if="progress.networkError">
          {{
            t(
              te(`shelf.errors.${progress.networkError}`)
                ? `shelf.errors.${progress.networkError}`
                : "shelf.errors.io",
            )
          }}
        </p>
        <p v-else-if="progress.failed">{{ t("shelf.errors.io") }}</p>
        <p v-if="progress.invalid">{{ t("shelf.errors.invalid") }}</p>
      </div>
      <CollectionOverview
        v-if="inCollections && overview && loaded"
        :busy="busy"
        @manage="show"
        @add="addBooks"
      />
      <LibraryOverview
        v-else-if="overview && loaded"
        :libraries="libraries"
        :busy="busy"
        :progress="progress"
        :problem="problem"
        :submit="run"
        @remove="show('remove', $event)"
        @saved="librarySaved"
        @error="error"
        @clear="problem = ''"
      />
      <section v-else-if="loaded && inCollections && !collection" class="welcome panel">
        <p>{{ t("shelf.unavailableCollection") }}</p>
        <a class="action" href="#collections">{{ t("shelf.allCollections") }}</a>
      </section>
      <section v-else-if="loaded && !current" class="welcome panel">
        <p>{{ t(requested ? "shelf.unavailable" : "shelf.intro") }}</p>
        <a class="action" href="#libraries">{{ t("shelf.overview") }}</a>
      </section>
      <template v-else-if="!overview && loaded && current">
        <div v-if="area === 'libraries' || collection" class="tools shelf-heading">
          <a
            class="chip shelf-back"
            :href="collection ? '#collections' : '#libraries'"
            :title="backLabel"
          >
            <ChevronLeft aria-hidden="true" /><span class="sr-only">{{ backLabel }}</span>
          </a>
          <h2 class="grow">{{ collection?.label ?? current.name }}</h2>
          <button
            v-if="collection"
            type="button"
            class="chip add-books"
            :disabled="busy"
            :title="t('shelf.addBooks')"
            :aria-label="t('shelf.addBooks')"
            @click="addBooks(collection)"
          >
            <Plus aria-hidden="true" /><span>{{ t("shelf.addBooks") }}</span>
          </button>
        </div>
        <div v-else class="tools">
          <select
            class="library-name"
            :aria-label="t('library')"
            :value="library"
            :disabled="working"
            @change="switchLibrary"
          >
            <option v-for="lib in libraries" :key="lib.id" :value="lib.id">{{ lib.name }}</option>
          </select>
        </div>
        <nav
          class="tools catalog-links"
          v-if="area === 'libraries' && current.catalogs?.length"
          :aria-label="t('catalogs')"
        >
          <strong>{{ t("catalogs") }}</strong>
          <a
            v-for="feed in current.catalogs"
            class="chip"
            :key="feed.id"
            :href="`#libraries/${current.id}/opds/${feed.id}`"
            ><Radio aria-hidden="true" />{{ feed.name }}<ChevronRight aria-hidden="true" /></a
          >
        </nav>
        <div class="tools notice panel" v-if="updatedCollection" role="status">
          <span class="grow">{{ t("shelf.addedTo", { name: updatedCollection.name }) }}</span>
          <a class="chip" :href="`#collections/${updatedCollection.id}`">{{
            t("shelf.openCollection")
          }}</a>
          <button
            type="button"
            class="chip"
            :aria-label="t('close')"
            @click="updatedCollection = undefined"
          >
            <X aria-hidden="true" />
          </button>
        </div>
        <div class="tools browsing">
          <div class="search">
            <Search aria-hidden="true" /><input
              type="search"
              v-model="filters.search"
              :aria-label="t('shelf.search')"
              :placeholder="t('shelf.searchHint')"
              :title="t('shelf.search')"
            >
          </div>
          <button
            type="button"
            class="chip"
            :aria-label="t('shelf.filters')"
            :aria-expanded="more"
            @click="more = !more"
          >
            <ListFilter aria-hidden="true" /><span>{{ t("shelf.filters") }}</span>
            <b v-if="hasFilters" class="filter-count">{{ activeFilters.length }}</b>
          </button>
          <div class="sort-control">
            <ArrowDownWideNarrow aria-hidden="true" />
            <select
              v-model="filters.sort"
              :aria-label="t('shelf.sort')"
              :title="t(`shelf.sorts.${filters.sort}`)"
            >
              <option v-for="id in sorts" :value="id" :key="id">
                {{ t(`shelf.sorts.${id}`) }}
              </option>
            </select>
          </div>
          <fieldset class="view-switch" :aria-label="t('shelf.view')">
            <button
              type="button"
              v-if="!inCollections"
              class="folder-toggle"
              :title="t('shelf.views.folder')"
              :aria-label="t('shelf.views.folder')"
              :aria-pressed="byFolder"
              @click="toggleFolders"
            >
              <FolderTree aria-hidden="true" />
            </button>
            <button
              v-for="(icon, id) in views"
              :key="id"
              type="button"
              :aria-label="t(`shelf.views.${id}`)"
              :title="t(`shelf.views.${id}`)"
              :aria-pressed="view === id"
              @click="view = id"
            >
              <component :is="icon" aria-hidden="true" />
            </button>
          </fieldset>
        </div>
        <div v-if="more" class="tools panel notice">
          <template v-for="(choices, key) in options" :key="key">
            <select
              v-if="(!inCollections && !byFolder) || key !== 'folder'"
              v-model="filters[key]"
              :aria-label="t(`shelf.${key}`)"
            >
              <option value="">{{ t(`shelf.${key}`) }}</option>
              <option v-for="value in choices" :key="value" :value="value">{{ value }}</option>
            </select>
          </template>
          <label v-if="area !== 'favorites'"
            ><input type="checkbox" v-model="filters.favorite">{{ t("favorites") }}</label
          >
          <label><input type="checkbox" v-model="filters.lost">{{ t("shelf.lost") }}</label>
          <select
            v-if="!inCollections && collections.length"
            v-model="filters.collection"
            :aria-label="t('collections')"
          >
            <option value="">{{ t("shelf.allCollections") }}</option>
            <option v-for="c in collections" :key="c.id" :value="c.id">{{ c.name }}</option>
          </select>
        </div>
        <div class="filter-tags" v-if="hasFilters">
          <button
            type="button"
            v-for="filter in activeFilters"
            :key="filter.key"
            :aria-label="t('jump.remove', { name: filter.label })"
            @click="filter.remove"
          >
            {{ filter.label }}<X aria-hidden="true" />
          </button>
        </div>
        <nav
          v-if="level"
          ref="trail"
          tabindex="-1"
          class="folder-path"
          :aria-label="t('shelf.path')"
        >
          <button
            v-if="path.length"
            type="button"
            :aria-label="t('net.up')"
            :title="t('net.up')"
            @click="openFolder(path.slice(0, -1))"
          >
            <ArrowUp aria-hidden="true" />
          </button>
          <div class="crumb" v-for="(label, i) in [current.name, ...level.crumbs]" :key="i">
            <ChevronRight v-if="i" aria-hidden="true" />
            <span v-if="i === path.length" aria-current="page">{{ label }}</span>
            <button v-else type="button" @click="openFolder(path.slice(0, i))">{{ label }}</button>
          </div>
        </nav>
        <div class="tools">
          <button
            v-for="action in level ? pinAction(path) : []"
            :key="action.label"
            type="button"
            class="chip"
            :title="t(action.description)"
            @click="action.run"
          >
            <component :is="action.icon" aria-hidden="true" />{{ t(action.label) }}
          </button>
          <strong aria-live="polite">
            <template v-if="children.length"
              >{{ t("shelf.folderCount", children.length) }} ·
            </template>
            {{ t("shelf.count", level?.total ?? matched.length) }}
          </strong>
          <button type="button" class="chip" v-if="hasFilters || filters.search" @click="clear">
            {{ t("shelf.clear") }}
          </button>
          <div class="grow"></div>
          <button
            type="button"
            class="chip"
            v-if="selected.length || (area === 'favorites' && visible.length)"
            @click="selected = selected.length ? [] : visible.map((b) => b.id)"
          >
            {{ t(selected.length ? "shelf.none" : "shelf.all") }}
          </button>
        </div>
        <div class="tools panel notice" v-if="selected.length">
          <strong>{{ t("shelf.selected", selected.length) }}</strong>
          <button
            type="button"
            class="chip"
            :disabled="busy"
            @click="run({ op: 'favorite', books: selected, enabled: true })"
          >
            {{ t("shelf.star") }}
          </button>
          <button
            type="button"
            class="chip"
            :disabled="busy"
            @click="run({ op: 'favorite', books: selected, enabled: false })"
          >
            {{ t("shelf.unstar") }}
          </button>
          <template v-if="collections.length">
            <select
              v-if="!collection || collections.length > 1"
              v-model="assign"
              :aria-label="t('shelf.target')"
            >
              <option v-for="c in collections" :key="c.id" :value="c.id">{{ c.name }}</option>
            </select>
            <button
              v-if="assign !== collection?.id"
              type="button"
              class="action"
              :disabled="busy"
              @click="run({ op: 'assign', books: selected, collection: assign, enabled: true })"
            >
              {{ t("shelf.assign") }}
            </button>
            <button
              type="button"
              class="chip"
              :disabled="busy"
              @click="run({ op: 'assign', books: selected, collection: assign, enabled: false })"
            >
              {{ t("shelf.detach") }}
            </button>
          </template>
          <a v-else class="chip" href="#collections">{{ t("shelf.allCollections") }}</a>
        </div>
        <div v-if="visibleFolders.length" :class="['folder-list', view]">
          <div class="folder-entry" v-for="dir in visibleFolders" :key="dir.key">
            <button
              type="button"
              class="folder-open"
              :title="dir.name"
              @click="openFolder([...path, dir.key])"
            >
              <span class="folder-art" aria-hidden="true">
                <BookCover
                  v-if="dir.preview"
                  class="folder-cover"
                  :book="dir.preview"
                  artwork-only
                />
                <component :is="dir.network ? Cloud : Folder" class="folder-symbol" />
              </span>
              <span class="folder-name">{{ dir.name }}</span>
              <small class="folder-count">{{ t("shelf.count", dir.count) }}</small>
            </button>
            <ActionMenu :name="dir.name" :actions="folderActions(dir)" />
          </div>
        </div>
        <p class="notice panel" v-if="!entries">
          {{
            t(
              hasFilters || filters.search
                ? "shelf.noMatch"
                : inCollections
                  ? "shelf.emptyCollection"
                  : level && path.length
                    ? "shelf.emptyFolder"
                    : area === "libraries" && current.catalogs?.length
                      ? "feeds.localEmpty"
                      : "shelf.start",
            )
          }}
        </p>
        <div v-if="visible.length" :class="['results', view]">
          <template v-for="(item, i) in visible" :key="item.id">
            <h2
              class="group"
              v-if="filters.sort === 'series' && (!i || visible[i - 1]?.series !== item.series)"
            >
              {{ item.series || t("shelf.noSeries") }}
            </h2>
            <article
              :class="{ chosen: selected.includes(item.id) }"
              @contextmenu="chooseCollection(item, $event)"
            >
              <button
                type="button"
                class="record"
                @click="openBook(item)"
                @keydown.shift.f10="chooseCollection(item, $event)"
                aria-haspopup="dialog"
                :aria-label="item.title"
                :aria-description="
                  [item.favorite && t('favorites'), readingLabel(item)]
                    .filter(Boolean)
                    .join(' · ') || undefined
                "
                :title="item.title"
              >
                <span v-if="coverLayout" class="book-art">
                  <BookCover :book="item" />
                  <Heart
                    v-if="item.favorite"
                    class="favorite-mark"
                    fill="currentColor"
                    aria-hidden="true"
                  />
                </span>
                <BookCover v-else-if="view === 'detailed'" :book="item" />
                <span class="caption">
                  <strong>
                    <Heart
                      v-if="!coverLayout && item.favorite"
                      class="favorite-mark"
                      fill="currentColor"
                      aria-hidden="true"
                    />
                    {{ item.title }}
                  </strong>
                  <span v-if="item.author">{{ item.author }}</span>
                  <span v-if="item.series">{{ item.series }} {{ item.number }}</span>
                  <small
                    >{{ [formats(item), availability(item)].filter(Boolean).join(" · ") }}
                    <b v-if="item.files.some(missing)">{{ t("shelf.lost") }}</b></small
                  >
                  <span v-if="view === 'detailed'">{{
                    [
                      item.language,
                      ...item.tags,
                      new Date(item.added * 1000).toLocaleDateString(locale),
                    ]
                      .filter(Boolean)
                      .join(" · ")
                  }}</span>
                </span>
                <span v-if="readingLabel(item)" class="shelf-progress" aria-hidden="true">
                  <BookCheck v-if="item.status === 'finished'" />
                  <progress v-else max="1" :value="item.progress ?? 0"></progress>
                  {{ readingLabel(item) }}
                </span>
              </button>
              <label class="select-book">
                <span class="sr-only">{{ t("shelf.select", { title: item.title }) }}</span>
                <input
                  type="checkbox"
                  v-model="selected"
                  :value="item.id"
                  :aria-label="t('shelf.select', { title: item.title })"
                ></label
              >
              <ActionMenu :name="item.title" :actions="bookActions(item)" />
              <span v-if="marked?.id === item.id" class="status-badge" role="status">
                {{ t(`journal.${marked.status}`) }}
              </span>
            </article>
          </template>
        </div>
        <div class="tools pages" v-if="entries > count">
          <button
            type="button"
            class="chip"
            :disabled="!page"
            :aria-label="t('shelf.previous')"
            @click="page--"
          >
            <ChevronLeft />
          </button>
          {{ (page + 1).toLocaleString(locale) }} /
          {{ Math.ceil(entries / count).toLocaleString(locale) }}
          <button
            type="button"
            class="chip"
            :disabled="(page + 1) * count >= entries"
            :aria-label="t('shelf.next')"
            @click="page++"
          >
            <ChevronRight />
          </button>
        </div>
      </template>
      <MembershipDialog
        v-if="membership && current"
        :target="membership"
        :library="current"
        :collections="collections"
        :busy="busy"
        :problem="problem"
        @close="membership = undefined"
        @add="(id, ids) => run({ op: 'assign', collection: id, books: ids, enabled: true })"
      />
      <dialog
        ref="modal"
        class="shelf-editor"
        :aria-label="t(`shelf.${intent}`)"
        @cancel="busy && $event.preventDefault()"
      >
        <form class="stack" @submit.prevent="confirm">
          <h2>{{ t(`shelf.${intent}`) }}</h2>
          <template v-if="editingName">
            <label class="stack"
              >{{ t("shelf.name") }}
              <input type="text" v-model="name" required maxlength="100" :disabled="busy">
            </label>
            <label v-if="intent === 'collection'" class="stack">
              {{ t("library") }}
              <select v-model="owner" required :disabled="busy">
                <option v-for="lib in libraries" :value="lib.id" :key="lib.id">
                  {{ lib.name }}
                </option>
              </select>
            </label>
          </template>
          <p v-else>
            {{
              t(intent === "remove" ? "shelf.confirmRemove" : "shelf.confirmCollection", {
                name: editing?.label ?? editing?.name,
              })
            }}
          </p>
          <p v-if="problem" role="alert" class="warning">{{ problem }}</p>
          <div class="tools editor-actions">
            <button type="button" class="chip" :disabled="busy" @click="modal?.close()">
              {{ t("cancel") }}
            </button>
            <button type="submit" class="action" :disabled="busy || (editingName && !name.trim())">
              {{
                t(
                  intent === "collection"
                    ? "shelf.createCollection"
                    : intent === "editCollection"
                      ? "shelf.save"
                      : `shelf.${intent}`,
                )
              }}
            </button>
          </div>
        </form>
      </dialog>
      <ReaderView
        v-if="reading"
        :key="readerRevision"
        @reload="readerRevision++"
        :book="reading.book.id"
        :file="reading.file"
        :title="reading.book.title"
        :back-label="t(book ? 'read.back' : 'read.backToBooks')"
        @exit="exitReader"
      />
      <dialog
        ref="confirmDownload"
        aria-labelledby="download-title"
        @close="folderPlan = undefined"
      >
        <section v-if="folderPlan" class="stack">
          <h2 id="download-title">{{ t("shelf.downloadConfirm", { name: folderPlan.name }) }}</h2>
          <strong
            >{{ t("shelf.downloadCount", folderPlan.plan.files.length) }}
            <template v-if="folderPlan.plan.bytes">
              · {{ megabyteLabel(folderPlan.plan.bytes, locale) }}</template
            >
            <template v-if="folderPlan.plan.unknownSize">
              · {{ t("shelf.downloadUnknown") }}</template
            >
          </strong>
          <p>{{ t("shelf.downloadScope") }}</p>
          <div class="tools">
            <button type="button" class="chip" @click="confirmDownload?.close()">
              {{ t("cancel") }}
            </button>
            <button
              type="button"
              class="action"
              @click="
                directory.enqueue(
                  library,
                  folderPlan.name,
                  folderPlan.plan.files,
                  folderPlan.plan.unknownSize ? 0 : folderPlan.plan.bytes,
                );
                confirmDownload?.close();
              "
            >
              <Download aria-hidden="true" />{{ t("shelf.downloadFolder") }}
            </button>
          </div>
        </section>
      </dialog>
      <dialog ref="details" class="book-info" :aria-label="book?.title" @close="closeInfo">
        <section v-if="book" class="stack">
          <div class="tools">
            <h2 class="grow">{{ book.title }}</h2>
            <button type="button" class="chip" :aria-label="t('close')" @click="details?.close()">
              <X />
            </button>
          </div>
          <p v-if="problem" role="alert">{{ problem }}</p>
          <DownloadNotice :report="progress" @close="progress = undefined" @error="error" />
          <form
            class="stack"
            v-if="edit && metadata"
            @submit.prevent="run({ op: 'save', book: book.id, data: metadata })"
          >
            <label v-for="key in fields" :key="key"
              >{{ t(`shelf.fields.${key}`)
              }}<textarea
                v-if="key === 'description' || key === 'custom'"
                v-model="metadata[key]"
                rows="4"
              ></textarea><input
                v-else
                type="text"
                v-model="metadata[key]"
                :required="key === 'title'"
              ></label
            >
            <div class="tools">
              <button class="chip" type="button" @click="edit = false">{{ t("cancel") }}</button
              ><button class="action" :disabled="busy" type="submit">{{ t("shelf.save") }}</button>
            </div>
          </form>
          <template v-else>
            <div class="book-summary">
              <BookCover :book="book" />
              <div class="grow stack">
                <strong v-if="book.author">{{ book.author }}</strong>
                <button
                  type="button"
                  class="action"
                  v-if="preferred"
                  :disabled="working || missing(preferred)"
                  @click="openBook(book, preferred.id, true)"
                >
                  {{ t("read.open", { format: preferred.format }) }}
                </button>
                <button
                  v-if="preferred && networkState(preferred) === 'remote'"
                  type="button"
                  class="chip"
                  :disabled="directory.pending(book.preferred)"
                  @click="downloadBook(book)"
                >
                  <Download aria-hidden="true" />{{ t("shelf.downloadBook") }}
                </button>
                <small v-if="preferred && networkState(preferred)">{{
                  t(networkState(preferred) === "cached" ? "shelf.cached" : "shelf.remote")
                }}</small>
                <span v-if="book.series || book.number">{{ book.series }} {{ book.number }}</span>
                <small v-if="book.tags.length">{{ book.tags.join(" · ") }}</small>
                <span
                  v-if="updatedCollection && book.collections.includes(updatedCollection.id)"
                  role="status"
                  >{{
                    t("shelf.addedTo", { name: updatedCollection.name })
                  }}</span
                >
              </div>
            </div>
            <BookProgress
              v-if="!reading && !edit"
              :key="book.id"
              :book="book"
              @changed="refreshBook"
            />
            <div class="book-actions">
              <button type="button" class="chip" :disabled="busy" @click="chooseCollection(book)">
                <Plus aria-hidden="true" />{{ t("shelf.assign") }}
              </button>
              <button type="button" class="chip" :disabled="busy || !facts" @click="editBook">
                <Pencil aria-hidden="true" />{{ t("shelf.edit") }}
              </button>
              <button
                type="button"
                class="chip"
                :disabled="busy"
                @click="run({ op: 'cover', book: book.id })"
              >
                <ImageIcon aria-hidden="true" />{{ t("shelf.cover") }}
              </button>
              <button
                type="button"
                class="chip"
                :disabled="busy"
                @click="run({ op: 'reset', book: book.id })"
              >
                <RotateCcw aria-hidden="true" />{{ t("shelf.restore") }}
              </button>
            </div>
            <dl v-if="facts">
              <template v-for="field in extraFields" :key="field">
                <template v-if="facts[field]">
                  <dt>{{ t(`shelf.fields.${field}`) }}</dt>
                  <dd>{{ facts[field] }}</dd>
                </template>
              </template>
            </dl>
            <h3>{{ t("shelf.preferred") }}</h3>
            <div class="panel notice" v-for="file in book.files" :key="file.id">
              <div class="tools">
                <button
                  type="button"
                  class="chip"
                  :aria-pressed="book.preferred === file.id"
                  :disabled="working || missing(file)"
                  @click="run({ op: 'prefer', book: book.id, file: file.id })"
                >
                  <Check v-if="book.preferred === file.id" />{{ file.format }}
                </button>
                <span v-if="file.size >= 0">{{ megabyteLabel(file.size, locale) }}</span>
                <button
                  type="button"
                  v-if="missing(file)"
                  class="action"
                  :disabled="busy"
                  @click="run({ op: 'relink', file: file.id })"
                >
                  {{ t("shelf.relink") }}
                </button>
              </div>
              <p v-if="!file.locations.length">{{ t("shelf.lost") }}</p>
              <p v-for="(loc, i) in file.locations" :key="i">
                {{ loc.folder }}{{ loc.name }} ·
                {{
                  t(
                    loc.missing
                      ? "shelf.lost"
                      : loc.cached
                        ? "shelf.cached"
                        : loc.remote
                          ? "shelf.networkLocation"
                          : loc.managed
                            ? "shelf.managed"
                            : "shelf.original",
                  )
                }}
              </p>
            </div>
          </template>
        </section>
      </dialog>
    </template>
  </div>
</template>
