<script setup lang="ts">
import {
  ArrowLeft,
  BookOpen,
  ChevronRight,
  Download,
  Folder,
  Plus,
  Radio,
  Search,
  ShieldCheck,
  Trash2,
} from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { onMounted, onUnmounted, ref } from "vue";
import type { Library, Named } from "../catalog";
import { useDirectory } from "../directory";
import { useNotifications } from "../notifications";
import TransferStats from "../TransferStats.vue";
import CatalogForm from "./CatalogForm.vue";
import { type Feed, listFeeds } from "./feeds";
import OfflineIndex from "./OfflineIndex.vue";
import { service, useLabels } from "./service";

const props = defineProps<{ source?: { library: string; feed: string } }>();
const directory = useDirectory();
interface Item {
  title: string;
  author: string;
  summary: string;
  browse: string;
  detail: string;
  cover: string;
  formats: { format: string; token: string }[];
}
interface PageData {
  title: string;
  next: string;
  previous: string;
  search: string;
  items: Item[];
}
interface Visit {
  token: string;
  query: string;
}
const notices = useNotifications();
const { t, failureKey } = useLabels(),
  native = isTauri();
const feeds = ref<Feed[]>([]),
  libraries = ref<Library[]>([]);
const current = ref<Named>(),
  page = ref<PageData>(),
  item = ref<Item>(),
  cover = ref(""),
  query = ref(""),
  library = ref(""),
  format = ref("");
const history = ref<Visit[]>([]);
const busy = ref(false),
  removing = ref(""),
  downloading = ref(false),
  saved = ref("");
const form = ref(false);
const progress = ref({ received: 0, total: 0, rate: 0 });
let startedAt = 0;
let timer: number | undefined;
const call = <T>(op: string, args: object = {}) =>
  service<T>("opds", op, { catalog: current.value?.id, ...args });
async function run(job: () => Promise<void>) {
  if (busy.value) return;
  busy.value = true;
  try {
    await job();
  } catch (e) {
    notices.post({ key: failureKey(e), error: true });
  } finally {
    busy.value = false;
  }
}
async function refresh() {
  feeds.value = await listFeeds();
  libraries.value = await directory.refresh();
  library.value = libraries.value[0]?.id ?? "";
}
async function openSource() {
  const source = props.source;
  if (!source) return;
  const shelf = (await directory.refresh()).find((l) => l.id === source.library);
  const feed = shelf?.catalogs?.find((f) => f.id === source.feed);
  if (!shelf || !feed) throw "catalogMissing";
  libraries.value = [shelf];
  library.value = shelf.id;
  current.value = feed;
  await loadPage();
}
async function loadPage(token = "", search = "", back = false) {
  const data = await call<PageData>("browse", { token, query: search });
  if (back) history.value.pop();
  else history.value.push({ token, query: search });
  page.value = data;
  item.value = undefined;
  query.value = "";
  window.scrollTo(0, 0);
}
function visit(token = "", search = "", back = false) {
  void run(() => loadPage(token, search, back));
}
function close() {
  if (item.value) {
    item.value = undefined;
    return;
  }
  const prior = history.value.at(-2);
  if (prior) {
    visit(prior.token, prior.query, true);
    return;
  }
  page.value = current.value = undefined;
  history.value = [];
}
function select(book: Item) {
  if (book.browse && !book.formats.length) {
    visit(book.browse);
    return;
  }
  item.value = book;
  cover.value = "";
  saved.value = "";
  format.value = book.formats[0]?.token ?? "";
  window.scrollTo(0, 0);
  if (book.cover)
    void run(async () => {
      cover.value = await call<string>("cover", { token: book.cover });
    });
}
let warned = false;
async function sample() {
  const start = startedAt;
  try {
    const data = await service<{ received: number; total: number }>("opds", "status");
    if (start === startedAt)
      progress.value = {
        ...data,
        rate: (data.received * 1000) / Math.max(1, performance.now() - start),
      };
  } catch {
    if (!warned && downloading.value && start === startedAt) {
      notices.post({ key: "tools.errors.failed", error: true });
      warned = true;
    }
  }
}
function download() {
  void run(async () => {
    const shelf = library.value;
    warned = false;
    startedAt = performance.now();
    progress.value = { received: 0, total: 0, rate: 0 };
    downloading.value = true;
    timer = window.setInterval(sample, 350);
    try {
      const id = await call<string>("download", { library: shelf, token: format.value });
      saved.value = `#libraries/${shelf}/${id}`;
      notices.post({
        key: "shelf.downloadDone",
        name: item.value?.title,
        link: { href: saved.value, label: "feeds.open" },
      });
      await directory.refresh();
    } finally {
      clearInterval(timer);
      downloading.value = false;
    }
  });
}
function cancel() {
  void service("opds", "cancel").catch((e) => {
    notices.post({ key: failureKey(e), error: true });
  });
}
function remove(id: string) {
  void run(async () => {
    await service("opds", "remove", { catalog: id });
    removing.value = "";
    await refresh();
  });
}
onMounted(() => {
  if (native) void run(props.source ? openSource : refresh);
});
onUnmounted(() => {
  clearInterval(timer);
  if (downloading.value) cancel();
});
</script>
<template>
  <div class="tools">
    <p class="panel" v-if="!native">{{ t("tools.native") }}</p>
    <template v-else>
      <div v-if="source" class="rowbar">
        <a class="quiet" :href="`#libraries/${source.library}`"
          ><ArrowLeft aria-hidden="true" />{{ libraries[0]?.name ?? t("libraries") }}</a
        >
        <strong v-if="current"><Radio aria-hidden="true" /> {{ current.name }}</strong>
      </div>

      <p v-if="busy && !downloading" role="status">{{ t("read.loading") }}</p>
      <CatalogForm
        v-if="form"
        @cancel="form = false"
        @saved="
          form = false;
          run(refresh);
        "
      />
      <template v-else-if="page">
        <div class="rowbar">
          <button
            type="button"
            class="quiet"
            v-if="!source || item || history.length > 1"
            :disabled="busy"
            @click="close"
          >
            <ArrowLeft />{{ t("tools.back") }}
          </button>
          <h2>{{ page.title || current?.name }}</h2>
        </div>
        <article class="panel" v-if="item">
          <img v-if="cover" class="preview-cover" :src="cover" alt="">
          <h2>{{ item.title }}</h2>
          <strong v-if="item.author">{{ item.author }}</strong>
          <p v-if="item.summary">{{ item.summary }}</p>
          <div v-if="item.detail">
            <button type="button" class="quiet" :disabled="busy" @click="visit(item.detail)">
              {{ t("feeds.detail") }}
            </button>
          </div>
          <p v-if="!item.formats.length">{{ t("feeds.unavailable") }}</p>
          <a v-else-if="!libraries.length" class="action" href="#libraries">{{
            t("cloud.makeLibrary")
          }}</a>
          <a v-else-if="saved" class="action" :href="saved"><BookOpen />{{ t("feeds.open") }}</a>
          <template v-else>
            <div class="fields">
              <label
                >{{ t("feeds.format")
                }}<select v-model="format" :disabled="busy">
                  <option v-for="f in item.formats" :key="f.token" :value="f.token">
                    {{ f.format }}
                  </option>
                </select></label
              >
              <label v-if="!source"
                >{{ t("journal.library")
                }}<select v-model="library" :disabled="busy">
                  <option v-for="l in libraries" :key="l.id" :value="l.id">{{ l.name }}</option>
                </select></label
              >
            </div>
            <p>{{ t("feeds.private") }}</p>
            <div class="stack" v-if="downloading">
              <progress
                :aria-label="t('feeds.download')"
                :max="progress.total || 1"
                :value="progress.total ? progress.received : undefined"
              ></progress>
              <div class="rowbar">
                <TransferStats :direct="progress" />
                <button type="button" class="quiet" @click="cancel">{{ t("cancel") }}</button>
              </div>
            </div>
            <div class="rowbar" v-else>
              <button
                type="button"
                class="action"
                :disabled="busy || !format || !library"
                @click="download"
              >
                <Download />{{ t("feeds.download") }}
              </button>
            </div>
          </template>
        </article>
        <template v-else>
          <form v-if="page.search" class="rowbar" @submit.prevent="visit(page.search, query)">
            <input
              type="search"
              v-model="query"
              required
              maxlength="220"
              :aria-label="t('feeds.search')"
              :placeholder="t('feeds.search')"
            ><button
              type="submit"
              class="quiet"
              :aria-label="t('feeds.search')"
              :disabled="busy || !query.trim()"
            >
              <Search />
            </button>
          </form>
          <p v-if="!page.items.length">{{ t("feeds.empty") }}</p>
          <div class="grid catalog-grid">
            <button
              type="button"
              class="panel explore"
              v-for="(b, i) in page.items"
              :key="i"
              :disabled="busy"
              @click="select(b)"
            >
              <span class="spine"
                ><Folder v-if="b.browse && !b.formats.length" /><BookOpen v-else /></span
              >
              <span
                ><strong>{{ b.title }}</strong><small>{{ b.author }}</small
                ><small>{{ b.formats.map((f) => f.format).join(" · ") }}</small></span
              ><ChevronRight />
            </button>
          </div>
          <div class="rowbar actions-wide">
            <button
              type="button"
              v-if="page.previous"
              class="quiet"
              :disabled="busy"
              @click="visit(page.previous)"
            >
              {{ t("feeds.previous") }}
            </button>
            <button
              type="button"
              v-if="page.next"
              class="quiet"
              :disabled="busy"
              @click="visit(page.next)"
            >
              {{ t("feeds.next") }}
            </button>
          </div>
        </template>
      </template>
      <div v-else-if="source" class="rowbar">
        <button v-if="!busy" class="quiet" type="button" @click="run(openSource)">
          {{ t("feeds.retry") }}
        </button>
      </div>
      <template v-else>
        <section class="heading">
          <Radio />
          <div>
            <h2>{{ t("feeds.discover") }}</h2>
            <p>{{ t("feeds.intro") }}</p>
          </div>
        </section>
        <div class="rowbar">
          <button type="button" class="action" :disabled="busy" @click="form = true">
            <Plus />{{ t("feeds.add") }}
          </button><a class="quiet" href="#libraries">{{ t("libraries") }}</a>
        </div>
        <div class="grid catalog-grid">
          <article class="panel" v-for="feed in feeds" :key="feed.id">
            <h3>{{ feed.name }}</h3>
            <OfflineIndex :feed="feed" :disabled="busy" @busy="busy = $event" />
            <p>{{ feed.server }}</p>
            <span v-if="feed.private" class="rowbar"><ShieldCheck />{{ t("feeds.auth") }}</span>
            <div class="rowbar">
              <button
                type="button"
                class="action"
                :disabled="busy"
                @click="
                  current = feed;
                  visit();
                "
              >
                {{ t("feeds.browse") }}<ChevronRight />
              </button>
              <button type="button" class="quiet" :disabled="busy" @click="removing = feed.id">
                <Trash2 />{{ t("feeds.remove") }}
              </button>
            </div>
            <div v-if="removing === feed.id" class="stack">
              <p>{{ t("feeds.keep") }}</p>
              <div class="rowbar">
                <button type="button" class="quiet" @click="removing = ''">{{ t("cancel") }}</button
                ><button type="button" class="quiet" :disabled="busy" @click="remove(feed.id)">
                  {{ t("cloud.forget") }}
                </button>
              </div>
            </div>
          </article>
        </div></template
      >
    </template>
  </div>
</template>
