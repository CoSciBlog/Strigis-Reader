<script setup lang="ts">
import {
  ArrowUp,
  Check,
  ChevronLeft,
  ChevronRight,
  Cloud,
  Files,
  Folder,
  FolderPlus,
  FolderTree,
  GalleryHorizontal,
  Heart,
  LayoutGrid,
  LibraryBig,
  List,
  ListFilter,
  Plus,
  RefreshCw,
  Rows3,
  Search,
  Settings2,
  X,
} from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import BookProgress from "./activity/BookProgress.vue";
import BookCover from "./BookCover.vue";
import {
  type Action,
  type Book,
  catalog,
  type FolderRoot,
  fields,
  folders,
  formats,
  type Library,
  type Metadata,
  missing,
  type Named,
  networkState,
  type Progress,
  type Results,
  selectBooks,
} from "./catalog";
import { folderLevel } from "./folders";
import NetworkFolders from "./NetworkFolders.vue";
import ReaderView from "./reader/ReaderView.vue";
import { useCloud } from "./sync/cloud";
import "./library.css";

const props = defineProps<{ area: string }>();
const emit = defineEmits<{ refreshRecent: [] }>();
const sorts = ["added", "title", "author", "series"];
const views = { grid: LayoutGrid, gallery: GalleryHorizontal, compact: List, detailed: Rows3 };
const native = isTauri();
const cloud = useCloud();
const { t, locale, te } = useI18n();
const libraries = ref<Library[]>([]);
const library = ref("");
const current = computed(() => libraries.value.find((item) => item.id === library.value));
const collections = ref<Named[]>([]);
const books = shallowRef<Book[]>([]);
const selected = ref<string[]>([]);
const assign = ref("");
const readingFile = ref("");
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
const intent = ref<"create" | "collection" | "remove" | "deleteCollection">("create");
const name = ref("");
const filters = reactive({
  search: "",
  format: "",
  folder: "",
  collection: "",
  sort: "added",
  favorite: props.area === "favorites",
  lost: false,
  series: "",
  tag: "",
});
const view = ref<keyof typeof views>("grid");
const roots = shallowRef<FolderRoot[]>([]);
const byFolder = ref(false);
const path = ref<string[]>([]);
const trail = ref<HTMLElement>();
const more = ref(props.area === "collections");
const busy = ref(false);
const problem = ref("");
const progress = ref<Progress>();
const page = ref(0);
const count = 24;
let timer: number | undefined;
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
  folder: unique(books.value.flatMap(folders)),
  format: unique(books.value.flatMap((b) => b.files.map((f) => f.format))),
  series: unique(books.value.map((b) => b.series)),
  tag: unique(books.value.flatMap((b) => b.tags)),
}));
const hasFilters = computed(
  () =>
    filters.format ||
    filters.folder ||
    filters.lost ||
    filters.tag ||
    filters.series ||
    filters.favorite ||
    filters.collection,
);
const stats = [
  "visited",
  "added",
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
function toggleFolders() {
  byFolder.value = !byFolder.value;
  filters.folder = "";
  navigate([]);
}
watch(filters, () => {
  page.value = 0;
  selected.value = [];
});
function show(action: typeof intent.value) {
  problem.value = "";
  intent.value = action;
  name.value = "";
  modal.value?.showModal();
}
function error(e: unknown) {
  const key = `shelf.errors.${String(e)}`;
  problem.value = t(te(key) ? key : "shelf.errors.io");
}
async function load(id = library.value) {
  const data = await catalog<Library[]>({ op: "list" });
  libraries.value = data;
  const next = data.find((l) => l.id === id)?.id ?? data[0]?.id ?? "";
  if (next !== library.value) {
    clear();
    navigate([]);
    progress.value = undefined;
    selected.value = [];
    assign.value = "";
  }
  library.value = next;
  const results = next
    ? await catalog<Results>({ op: "books", library: next })
    : { items: [], collections: [] };
  roots.value = results.roots ?? [];
  if (path.value.length && !roots.value.some((root) => root.id === path.value[0])) navigate([]);
  books.value = results.items;
  collections.value = results.collections;
  if (!collections.value.some((c) => c.id === assign.value))
    assign.value = collections.value[0]?.id ?? "";
  page.value = Math.min(page.value, Math.max(0, Math.ceil(entries.value / count) - 1));
}
async function run(action: Action) {
  if (busy.value) return;
  busy.value = true;
  problem.value = "";
  const scanning = action.op === "scan" || action.op === "relink" || action.op === "connectNetwork";
  try {
    if (scanning) {
      progress.value = undefined;
      follow();
    }
    const result = await catalog<string | Progress>(action);
    if (scanning) {
      stop();
      progress.value = result as Progress;
    }
    if (action.op === "collection") {
      filters.collection = result as string;
      assign.value = filters.collection;
      more.value = true;
    }
    if (action.op === "deleteCollection") filters.collection = "";
    if (action.op === "disconnectNetwork") progress.value = undefined;
    await load(action.op === "create" ? (result as string) : library.value);
    if (scanning || action.op === "remove" || action.op === "disconnectNetwork")
      emit("refreshRecent");
    if (action.op === "save" || action.op === "reset" || action.op === "prefer") {
      edit.value = false;
      await readDetails(action.book);
      details.value?.scrollTo(0, 0);
    }
    if (action.op === "assign" || action.op === "favorite") selected.value = [];
    modal.value?.close();
  } catch (e) {
    error(e);
  } finally {
    if (scanning) {
      stop();
      if (problem.value) progress.value = undefined;
    }
    busy.value = false;
  }
}
function confirm() {
  switch (intent.value) {
    case "create":
      return run({ op: "create", name: name.value });
    case "remove":
      return run({ op: "remove", library: library.value });
    case "collection":
      return run({ op: "collection", library: library.value, name: name.value });
    case "deleteCollection":
      return run({ op: "deleteCollection", id: filters.collection });
  }
}
function stop() {
  window.clearInterval(timer);
  timer = undefined;
}
function follow(resume = false) {
  stop();
  timer = window.setInterval(async () => {
    try {
      const status = await catalog<Progress>({ op: "status" });
      if (timer === undefined) return;
      progress.value = status;
      if (resume && !status.busy) {
        stop();
        busy.value = false;
        await load();
      }
    } catch (e) {
      error(e);
    }
  }, 350);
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
  busy.value = true;
  load((event.target as HTMLSelectElement).value)
    .catch(error)
    .finally(() => {
      busy.value = false;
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
function configure(field: "copy" | "recursive" | "evictFinished", event: Event) {
  run({
    op: "configure",
    library: library.value,
    copy: Boolean(current.value?.copy),
    recursive: Boolean(current.value?.recursive),
    evictFinished: Boolean(current.value?.evictFinished),
    [field]: (event.target as HTMLInputElement).checked,
  });
}
function favorite(item: Book) {
  run({ op: "favorite", books: [item.id], enabled: !item.favorite });
}
function availability(item: Book) {
  const file = item.files.find((f) => f.id === item.preferred);
  const state = file && networkState(file);
  if (!state) return "";
  return t(state === "cached" ? "shelf.cached" : "shelf.networkLocation");
}
onMounted(async () => {
  if (!native) return;
  try {
    const [, lib, target, action, file] = location.hash.split("/");
    await load(lib);
    const item = books.value.find((b) => b.id === target);
    if (item) {
      inspect(item);
      const edition = file ? item.files.find((entry) => entry.id === file) : preferred.value;
      if (action === "read" && edition && !missing(edition)) {
        details.value?.close();
        readingFile.value = edition.id;
      }
    }
    const status = await catalog<Progress>({ op: "status" });
    if (status.busy) {
      busy.value = true;
      progress.value = status;
      follow(true);
    }
  } catch (e) {
    error(e);
  }
});
onUnmounted(stop);
</script>
<template>
  <div class="catalog">
    <p v-if="!native" class="panel notice">{{ t("shelf.preview") }}</p>
    <template v-else>
      <p v-if="problem" role="alert" class="warning">{{ problem }}</p>
      <section v-if="!current" class="welcome panel">
        <LibraryBig aria-hidden="true" />
        <h2>{{ t("shelf.welcome") }}</h2>
        <p>{{ t("shelf.intro") }}</p>
        <button type="button" class="action" @click="show('create')">
          <Plus />{{ t("shelf.create") }}
        </button>
      </section>
      <template v-else>
        <div class="tools sources">
          <select
            class="library-name"
            :aria-label="t('library')"
            :value="library"
            :disabled="busy"
            @change="switchLibrary"
          >
            <option v-for="lib in libraries" :key="lib.id" :value="lib.id">{{ lib.name }}</option>
          </select>
          <button
            type="button"
            class="chip"
            :title="t('shelf.create')"
            :aria-label="t('shelf.create')"
            :disabled="busy"
            @click="show('create')"
          >
            <Plus />
          </button>
          <div class="grow"></div>
          <button
            type="button"
            class="action"
            :disabled="busy"
            @click="run({ op: 'scan', library, mode: 'files' })"
          >
            <Files />{{ t("shelf.files") }}
          </button>
          <button
            type="button"
            class="chip"
            :disabled="busy"
            @click="run({ op: 'scan', library, mode: 'folder' })"
          >
            <FolderPlus />{{ t("shelf.folderAdd") }}
          </button>
          <NetworkFolders
            :key="library"
            :library="current"
            :busy="busy"
            :progress="progress"
            :problem="problem"
            :submit="run"
            @clear="problem = ''"
          />
          <button
            type="button"
            class="chip"
            :disabled="busy"
            :title="t('shelf.refresh')"
            :aria-label="t('shelf.refresh')"
            @click="run({ op: 'scan', library, mode: 'refresh' })"
          >
            <RefreshCw />
          </button>
        </div>
        <details class="config">
          <summary><Settings2 />{{ t("shelf.config") }}</summary>
          <div class="tools">
            <label
              ><input
                type="checkbox"
                :checked="!!current.recursive"
                :disabled="busy"
                @change="configure('recursive', $event)"
              >{{ t("shelf.recursive") }}</label
            >
            <label
              ><input
                type="checkbox"
                :checked="!!current.copy"
                :disabled="busy"
                @change="configure('copy', $event)"
              >{{ t("shelf.copy") }}</label
            >
            <label>
              <input
                type="checkbox"
                :checked="!!current.evictFinished"
                :disabled="busy"
                @change="configure('evictFinished', $event)"
              >
              {{ t("shelf.evictFinished") }}
            </label>
            <button type="button" class="chip" :disabled="busy" @click="show('remove')">
              {{ t("shelf.remove") }}
            </button>
          </div>
          <p>{{ t("shelf.copyHint") }}</p>
          <p>{{ t("shelf.cacheHint") }}</p>
        </details>
        <div v-if="progress" class="panel notice" role="status">
          <div class="tools">
            <strong>{{
              t(
                progress.busy
                  ? "shelf.scanning"
                  : progress.cancelled
                    ? "shelf.stopped"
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
        <div class="tools browsing">
          <div class="search">
            <Search /><input
              type="search"
              v-model="filters.search"
              :aria-label="t('shelf.search')"
              :placeholder="t('shelf.search')"
            >
          </div>
          <button
            type="button"
            class="chip"
            :aria-label="t('shelf.filters')"
            :aria-expanded="more"
            @click="more = !more"
          >
            <ListFilter /><span>{{ t("shelf.filters") }}</span>
          </button>
          <select v-model="filters.sort" :aria-label="t('shelf.sort')">
            <option v-for="id in sorts" :value="id" :key="id">{{ t(`shelf.sorts.${id}`) }}</option>
          </select>
          <fieldset class="view-switch" :aria-label="t('shelf.view')">
            <button
              type="button"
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
              v-if="!byFolder || key !== 'folder'"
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
          <select v-model="filters.collection" :aria-label="t('collections')">
            <option value="">{{ t("shelf.allCollections") }}</option>
            <option v-for="c in collections" :key="c.id" :value="c.id">{{ c.name }}</option>
          </select>
          <button type="button" class="chip" :disabled="busy" @click="show('collection')">
            <Plus />{{ t("shelf.collection") }}
          </button>
          <button
            type="button"
            v-if="filters.collection"
            class="chip"
            :disabled="busy"
            @click="show('deleteCollection')"
          >
            {{ t("shelf.deleteCollection") }}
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
            v-if="visible.length"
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
            <select v-model="assign" :aria-label="t('shelf.target')">
              <option v-for="c in collections" :key="c.id" :value="c.id">{{ c.name }}</option>
            </select>
            <button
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
          <button type="button" v-else class="chip" @click="show('collection')">
            {{ t("shelf.collection") }}
          </button>
        </div>
        <div v-if="visibleFolders.length" class="folder-list">
          <button
            type="button"
            v-for="dir in visibleFolders"
            :key="dir.key"
            :title="dir.name"
            @click="openFolder([...path, dir.key])"
          >
            <Cloud v-if="dir.network" aria-hidden="true" /><Folder v-else aria-hidden="true" />
            <span>{{ dir.name }}</span>
            <small>{{ t("shelf.count", dir.count) }}</small>
            <ChevronRight aria-hidden="true" />
          </button>
        </div>
        <p class="notice panel" v-if="!entries">
          {{
            t(
              hasFilters || filters.search
                ? "shelf.noMatch"
                : level && path.length
                  ? "shelf.emptyFolder"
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
            <article :class="{ chosen: selected.includes(item.id) }">
              <button
                type="button"
                class="record"
                @click="inspect(item)"
                :aria-label="item.title"
                :title="item.title"
              >
                <BookCover v-if="view !== 'compact'" :book="item" />
                <span class="caption">
                  <strong>{{ item.title }}</strong>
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
              <button
                type="button"
                class="heart"
                :disabled="busy"
                :aria-pressed="!!item.favorite"
                :aria-label="t(item.favorite ? 'shelf.unstar' : 'shelf.star')"
                @click="favorite(item)"
              >
                <Heart :fill="item.favorite ? 'currentColor' : 'none'" />
              </button>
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
      <dialog ref="modal" :aria-label="t(`shelf.${intent}`)">
        <form class="stack" @submit.prevent="confirm">
          <h2>{{ t(`shelf.${intent}`) }}</h2>
          <p v-if="problem" role="alert">{{ problem }}</p>
          <label v-if="intent === 'create' || intent === 'collection'"
            >{{ t("shelf.name") }}<input type="text" v-model="name" required maxlength="100"></label
          >
          <p v-else>
            {{ t(intent === "remove" ? "shelf.confirmRemove" : "shelf.confirmCollection") }}
          </p>
          <div class="tools">
            <button type="button" class="chip" @click="modal?.close()">{{ t("cancel") }}</button
            ><button type="submit" class="action" :disabled="busy">
              {{ t(`shelf.${intent}`) }}
            </button>
          </div>
        </form>
      </dialog>
      <ReaderView
        v-if="readingFile && book"
        :key="readerRevision"
        @reload="readerRevision++"
        :book="book.id"
        :file="readingFile"
        :title="book.title"
        @exit="
          readingFile = '';
          details?.showModal();
          refreshBook();
          cloud.trigger('onClose', library);
        "
      />
      <dialog
        ref="details"
        class="book-info"
        :aria-label="book?.title"
        @close="!readingFile && emit('refreshRecent')"
      >
        <section v-if="book" class="stack">
          <div class="tools">
            <h2 class="grow">{{ book.title }}</h2>
            <button type="button" class="chip" :aria-label="t('close')" @click="details?.close()">
              <X />
            </button>
          </div>
          <p v-if="problem" role="alert">{{ problem }}</p>
          <BookProgress
            v-if="!readingFile && !edit"
            :key="book.id"
            :book="book.id"
            @finished="refreshBook"
          />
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
            <div class="tools">
              <BookCover :book="book" />
              <div class="grow stack">
                <strong>{{ book.author }}</strong>
                <button
                  type="button"
                  class="action"
                  v-if="preferred"
                  :disabled="busy || missing(preferred)"
                  @click="
                    details?.close();
                    readingFile = preferred.id;
                  "
                >
                  {{ t("read.open", { format: preferred.format }) }}
                </button>
                <small v-if="preferred && networkState(preferred)">{{
                  t(networkState(preferred) === "cached" ? "shelf.cached" : "shelf.remote")
                }}</small>
                <span>{{ book.series }} {{ book.number }}</span>
                <span>{{ book.tags.join(" · ") }}</span>
                <button type="button" class="action" :disabled="busy || !facts" @click="editBook">
                  {{ t("shelf.edit") }}
                </button>
                <button
                  type="button"
                  class="chip"
                  :disabled="busy"
                  @click="run({ op: 'cover', book: book.id })"
                >
                  {{ t("shelf.cover") }}
                </button>
                <button
                  type="button"
                  class="chip"
                  :disabled="busy"
                  @click="run({ op: 'reset', book: book.id })"
                >
                  {{ t("shelf.restore") }}
                </button>
              </div>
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
                  :disabled="busy || missing(file)"
                  @click="run({ op: 'prefer', book: book.id, file: file.id })"
                >
                  <Check v-if="book.preferred === file.id" />{{ file.format }}
                </button>
                <span v-if="file.size >= 0">{{
                  file.size.toLocaleString(locale, { style: "unit", unit: "byte" })
                }}</span>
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
