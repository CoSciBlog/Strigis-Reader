<script setup lang="ts">
import {
  Activity,
  ArrowLeft,
  ChevronLeft,
  ChevronRight,
  List,
  Search,
  SkipBack,
  SkipForward,
  SlidersHorizontal,
  X,
} from "@lucide/vue";
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import { Engine } from "./engine";
import type { Adapter, Anchor, Result, Settings } from "./types";
import { Viewport } from "./viewport";
import "./reader.css";

const props = defineProps<{ book: string; file: string; title: string }>();
const emit = defineEmits<{ exit: [] }>();
const { t, te, locale } = useI18n();
const engine = new Engine(props.book, props.file);
const root = ref<HTMLElement>();
const dialog = ref<HTMLDialogElement>();
const adapter = shallowRef<Adapter>();
const options = reactive<Settings>({
  layout: "paged",
  rtl: false,
  fit: "screen",
  zoom: 1,
  size: 115,
});
const panel = ref("");
const issue = ref("");
const loading = ref(true);
const searching = ref(false);
const query = ref("");
const hits = ref<Result[]>([]);
const searched = ref(false);
const index = ref(0);
const target = ref(1);
const page = ref(1);
const pages = ref(1);
const fraction = ref(0);
const chapter = ref(0);
const revision = ref(0);
const total = computed(() => adapter.value?.sections.length ?? 0);
const menus = computed(() =>
  [
    { id: "contents", icon: List },
    { id: "find", icon: Search },
    { id: "layout", icon: SlidersHorizontal },
    { id: "metrics", icon: Activity },
  ].filter((item) => item.id !== "find" || adapter.value?.search),
);
const fits = ["screen", "width", "height"];
const fixed = computed(() => Boolean(adapter.value?.page));
const names = computed(
  () =>
    adapter.value?.sections.map(
      (s, i) =>
        s.title ||
        t(fixed.value ? "read.page" : "read.section", { n: (i + 1).toLocaleString(locale.value) }),
    ) ?? [],
);
function percent(f: number) {
  return f.toLocaleString(locale.value, { style: "percent", maximumFractionDigits: 1 });
}
let viewport: Viewport | undefined;
let position: Anchor | undefined;
let saveTimer: number | undefined;
let resizeTimer: number | undefined;
let scrollTimer: number | undefined;
let observer: ResizeObserver | undefined;
let closing = false;
let renderId = 0;
function error(reason: unknown) {
  if (closing || (reason instanceof DOMException && reason.name === "AbortError")) return;
  const code = reason instanceof Error ? reason.message : String(reason);
  const key = `read.errors.${code}`;
  issue.value = t(te(key) ? key : "read.errors.invalid");
}
function flush() {
  clearTimeout(saveTimer);
  if (position && !closing) engine.save(position, fraction.value).catch(error);
}
function record() {
  if (!viewport || closing || loading.value || !viewport.sheet) return;
  position = viewport.position();
  fraction.value = viewport.progress(position);
  chapter.value = position.ratio;
  page.value = viewport.column + 1;
  pages.value = viewport.columns;
  clearTimeout(saveTimer);
  saveTimer = window.setTimeout(flush, 300);
}
async function show(n: number, anchor?: Anchor, end = false) {
  if (!viewport || n < 0 || n >= total.value || closing) return;
  const id = ++renderId;
  loading.value = true;
  issue.value = "";
  try {
    if (!(await viewport.show(n, anchor, end)) || id !== renderId) return;
    index.value = n;
    target.value = n + 1;
    loading.value = false;
    record();
  } catch (e) {
    if (id === renderId) error(e);
  } finally {
    if (id === renderId) {
      loading.value = false;
      revision.value++;
    }
  }
}
function jump(n: number, offset = 0) {
  panel.value = "";
  engine.stopSearch();
  void show(n, { key: adapter.value?.sections[n]?.key ?? "", offset, ratio: 0 });
  root.value?.focus({ preventScroll: true });
}
function step(by: number) {
  if (!viewport || !root.value) return;
  const el = root.value;
  if (viewport.vertical || (fixed.value && el.scrollHeight > el.clientHeight)) {
    if (
      (by > 0 && el.scrollTop + el.clientHeight < el.scrollHeight - 1) ||
      (by < 0 && el.scrollTop > 1)
    ) {
      el.scrollBy(0, by * el.clientHeight * 0.9);
      return;
    }
  }
  if (!fixed.value && viewport.column + by >= 0 && viewport.column + by < viewport.columns) {
    viewport.moveColumn(viewport.column + by);
    record();
    return;
  }
  const next = index.value + by * viewport.spread;
  if (next < 0 && index.value === 0) return;
  void show(Math.max(0, next), undefined, by < 0);
}
function scroll() {
  if (loading.value || closing) return;
  clearTimeout(scrollTimer);
  scrollTimer = window.setTimeout(() => {
    if (!viewport || loading.value || closing) return;
    const active = viewport.adjacent();
    if (active !== index.value) void show(active, viewport.position(active));
    else record();
  }, 110);
}
function update() {
  if (!adapter.value) return;
  const saved = position;
  void show(index.value, saved);
}
function resize() {
  clearTimeout(resizeTimer);
  resizeTimer = window.setTimeout(update, 160);
}
function toggle(id: string) {
  panel.value = panel.value === id ? "" : id;
  if (!panel.value) root.value?.focus({ preventScroll: true });
  revision.value++;
  if (panel.value !== "find") engine.stopSearch();
}
async function find() {
  searching.value = true;
  searched.value = false;
  hits.value = [];
  try {
    hits.value = await engine.find(query.value);
    searched.value = true;
  } catch (e) {
    error(e);
  } finally {
    searching.value = false;
    revision.value++;
  }
}
function key(event: KeyboardEvent) {
  if (
    event.target instanceof HTMLInputElement ||
    event.target instanceof HTMLSelectElement ||
    event.altKey ||
    event.metaKey ||
    event.ctrlKey
  )
    return;
  let by = 0;
  if (event.key === "ArrowLeft") by = options.rtl ? 1 : -1;
  if (event.key === "ArrowRight") by = options.rtl ? -1 : 1;
  if (event.key === "PageUp") by = -1;
  if (
    event.key === "PageDown" ||
    (event.code === "Space" && !(event.target instanceof HTMLButtonElement))
  )
    by = 1;
  if (by) {
    event.preventDefault();
    if (event.shiftKey) jump(index.value + by);
    else step(by);
  } else if (event.key === "Home") {
    event.preventDefault();
    jump(0);
  } else if (event.key === "End") {
    event.preventDefault();
    void show(total.value - 1, undefined, true);
  }
}
let pointer: { x: number; y: number; left: number; top: number } | undefined;
function down(event: PointerEvent) {
  if (!root.value || !event.isPrimary) return;
  pointer = {
    x: event.clientX,
    y: event.clientY,
    left: root.value.scrollLeft,
    top: root.value.scrollTop,
  };
  if (fixed.value && event.pointerType === "mouse") root.value.setPointerCapture(event.pointerId);
}
function move(event: PointerEvent) {
  if (!root.value || !pointer || event.pointerType !== "mouse" || !fixed.value) return;
  root.value.scrollLeft = pointer.left + pointer.x - event.clientX;
  root.value.scrollTop = pointer.top + pointer.y - event.clientY;
}
function up(event: PointerEvent) {
  if (!root.value || !pointer) return;
  const dx = event.clientX - pointer.x,
    dy = event.clientY - pointer.y;
  pointer = undefined;
  if (root.value.scrollWidth > root.value.clientWidth + 1 || !window.getSelection()?.isCollapsed)
    return;
  if (Math.abs(dx) > 55 && Math.abs(dx) > 1.5 * Math.abs(dy))
    step((dx < 0 ? 1 : -1) * (options.rtl ? -1 : 1));
  else if (Math.abs(dx) + Math.abs(dy) < 8) {
    const at = (event.clientX - root.value.getBoundingClientRect().left) / root.value.clientWidth;
    if (at < 0.18 || at > 0.82) step((at < 0.18 ? -1 : 1) * (options.rtl ? -1 : 1));
  }
}
let lastWheel = 0;
function wheel(e: WheelEvent) {
  if (
    !root.value ||
    e.ctrlKey ||
    viewport?.vertical ||
    root.value.scrollHeight > root.value.clientHeight + 1 ||
    Math.abs(e.deltaY) < 10
  )
    return;
  if (performance.now() - lastWheel > 280) {
    lastWheel = performance.now();
    step(Math.sign(e.deltaY));
  }
}
async function exit() {
  if (closing) return;
  record();
  flush();
  closing = true;
  viewport?.dispose();
  observer?.disconnect();
  try {
    await engine.close();
  } catch {
    issue.value = t("read.errors.database");
    closing = false;
    return;
  }
  dialog.value?.close();
  emit("exit");
}
const metrics = computed(() => {
  void revision.value;
  if (!adapter.value) return {};
  const bytes = Array.from(root.value?.querySelectorAll("canvas") ?? []).reduce(
    (n, c) => n + c.width * c.height * 4,
    0,
  );
  return {
    format: engine.source.info.format,
    adapter: engine.active.name,
    open: Math.round(engine.openTime),
    render: Math.round(engine.renderTime),
    position: [index.value + 1, total.value, percent(fraction.value)].join(" / "),
    cache: engine.cached,
    bytes: bytes.toLocaleString(locale.value),
    failures: engine.failures,
    capabilities: [
      ...engine.active.layouts,
      ...(engine.active.search ? ["find"] : []),
      ...(engine.active.selection ? ["select"] : []),
    ]
      .map((k) => t(`read.${k}`))
      .join(", "),
  };
});
onMounted(async () => {
  dialog.value?.showModal();
  document.addEventListener("visibilitychange", flush);
  window.addEventListener("pagehide", flush);
  try {
    const restored = await engine.open();
    adapter.value = engine.active;
    options.layout = engine.active.page ? "single" : "paged";
    await nextTick();
    if (!root.value || closing) return;
    viewport = new Viewport(engine, root.value, options);
    await show(restored.index, restored.anchor ?? undefined);
    if (closing) return;
    let initial = true;
    observer = new ResizeObserver(() => {
      if (!initial) resize();
      initial = false;
    });
    observer.observe(root.value);
    root.value.focus();
  } catch (e) {
    error(e);
    loading.value = false;
  }
});
onUnmounted(() => {
  observer?.disconnect();
  viewport?.dispose();
  clearTimeout(resizeTimer);
  clearTimeout(scrollTimer);
  clearTimeout(saveTimer);
  document.removeEventListener("visibilitychange", flush);
  window.removeEventListener("pagehide", flush);
  if (!closing) {
    flush();
    closing = true;
    void engine.close().catch(error);
  }
});
</script>
<template>
  <dialog
    class="reader"
    ref="dialog"
    :aria-label="title"
    @cancel.prevent="panel ? toggle(panel) : exit()"
    @keydown="key"
  >
    <div class="reader-shell">
      <div class="reader-bar">
        <button type="button" :aria-label="t('read.back')" @click="exit"><ArrowLeft /></button>
        <strong>{{ title }}</strong>
        <template v-if="adapter">
          <button
            type="button"
            v-for="menu in menus"
            :key="menu.id"
            :title="t(`read.${menu.id}`)"
            :aria-label="t(`read.${menu.id}`)"
            :aria-pressed="panel === menu.id"
            @click="toggle(menu.id)"
          >
            <component :is="menu.icon" />
          </button>
        </template>
      </div>
      <div class="reading-area">
        <section
          ref="root"
          class="reader-stage"
          tabindex="-1"
          :aria-label="t('read.content')"
          @scroll="scroll"
          @pointerdown="down"
          @pointermove="move"
          @pointerup="up"
          @pointercancel="pointer = undefined"
          @wheel="wheel"
        ></section>
        <p class="reader-message" role="status" v-if="loading">{{ t("read.loading") }}</p>
        <p class="reader-message" role="alert" v-if="issue">{{ issue }}</p>
        <aside v-if="panel && adapter" class="reader-panel">
          <div class="reader-bar">
            <h2>{{ t(`read.${panel}`) }}</h2>
            <button type="button" :aria-label="t('close')" @click="toggle(panel)"><X /></button>
          </div>
          <template v-if="panel === 'contents'">
            <form @submit.prevent="jump(target - 1)">
              <label
                >{{ t("read.go")
                }}<input type="number" v-model.number="target" min="1" :max="total" required></label
              >
              <button type="submit">{{ t("read.jump") }}</button>
            </form>
            <button
              type="button"
              v-for="(label, i) in names"
              :key="i"
              :aria-current="i === index ? 'page' : undefined"
              @click="jump(i)"
            >
              {{ label }}
            </button>
          </template>
          <template v-if="panel === 'find'">
            <form @submit.prevent="find">
              <input
                type="search"
                v-model="query"
                required
                maxlength="120"
                :aria-label="t('read.find')"
              >
              <button type="submit" :disabled="searching">{{ t("read.find") }}</button>
            </form>
            <button type="button" v-if="searching" @click="engine.stopSearch()">
              {{ t("cancel") }}
            </button>
            <p v-if="searched">
              {{ hits.length === 100 ? t("read.limit") : t("read.matches", hits.length) }}
            </p>
            <button
              type="button"
              v-for="(hit, i) in hits"
              :key="i"
              @click="jump(hit.index, hit.offset)"
            >
              <strong>{{ names[hit.index] }}</strong>{{ hit.excerpt }}
            </button>
          </template>
          <template v-if="panel === 'layout'">
            <label
              >{{ t("read.mode")
              }}<select v-model="options.layout" @change="update">
                <option v-for="layout in adapter.layouts" :value="layout" :key="layout">
                  {{ t(`read.${layout}`) }}
                </option>
              </select></label
            >
            <label
              >{{ t("read.direction")
              }}<select v-model="options.rtl" @change="update">
                <option :value="false">{{ t("read.ltr") }}</option>
                <option :value="true">{{ t(fixed ? "read.manga" : "read.rtl") }}</option>
              </select></label
            >
            <template v-if="fixed">
              <label
                >{{ t("read.fit")
                }}<select v-model="options.fit" @change="update">
                  <option v-for="fit in fits" :key="fit" :value="fit">
                    {{ t(`read.${fit}`) }}
                  </option>
                </select></label
              >
              <label
                >{{ t("read.zoom") }} · {{ percent(options.zoom)
                }}<input
                  type="range"
                  min="1"
                  max="4"
                  step=".25"
                  v-model.number="options.zoom"
                  @change="update"
                ></label
              >
            </template>
            <label v-else
              >{{ t("read.size") }} · {{ percent(options.size / 100)
              }}<input
                type="range"
                min="80"
                max="200"
                step="5"
                v-model.number="options.size"
                @change="update"
              ></label
            >
          </template>
          <dl v-if="panel === 'metrics'">
            <template v-for="(v, k) in metrics" :key="k"
              ><dt>{{ t(`read.stats.${k}`) }}</dt>
              <dd>{{ v }}</dd></template
            >
          </dl>
        </aside>
      </div>
      <div class="reader-footer" v-if="adapter">
        <progress :value="fraction" max="1" :aria-label="t('read.progress')"></progress>
        <div class="reader-bar" :dir="options.rtl ? 'rtl' : 'ltr'">
          <button
            type="button"
            v-if="!fixed"
            :disabled="index === 0"
            :aria-label="t('read.prevChapter')"
            @click="jump(index - 1)"
          >
            <SkipBack />
          </button>
          <button type="button" :aria-label="t('read.prev')" @click="step(-1)">
            <ChevronLeft />
          </button>
          <div class="read-status" dir="ltr">
            <strong>{{ percent(fraction) }}</strong>
            <span>{{ names[index] }} · {{ index + 1 }} / {{ total }}</span>
            <small v-if="!fixed">{{
              pages > 1
                ? t("read.column", { n: page, count: pages })
                : t("read.local", { n: percent(chapter) })
            }}</small>
          </div>
          <button type="button" :aria-label="t('read.next')" @click="step(1)">
            <ChevronRight />
          </button>
          <button
            type="button"
            v-if="!fixed"
            :disabled="index >= total - 1"
            :aria-label="t('read.nextChapter')"
            @click="jump(index + 1)"
          >
            <SkipForward />
          </button>
        </div>
      </div>
    </div>
  </dialog>
</template>
