<script setup lang="ts">
import {
  ArrowLeft,
  ChevronLeft,
  ChevronRight,
  Ellipsis,
  Eye,
  ListOrdered,
  SkipBack,
  SkipForward,
  X,
} from "@lucide/vue";
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { usePreferences } from "../preferences";
import { vSettingControls } from "../settingControls";
import { useCloud } from "../sync/cloud";
import { Engine } from "./engine";
import ImageViewer from "./ImageViewer.vue";
import type { Adapter, Anchor, Result, Settings } from "./types";
import { Viewport } from "./viewport";
import "./reader.css";
import { clearPaint, type Passage, paint, selection, startsInView } from "../activity/anchors";
import { ReadingClock } from "../activity/clock";
import { activity, diagnostic, type Mark } from "../activity/data";
import Notebook from "../activity/ReaderNotebook.vue";
import ReaderQuickMarks from "../activity/ReaderQuickMarks.vue";
import type { Cue } from "./cues";
import { android, Device, voiceState, warn } from "./device";
import { fontReady, localFont } from "./font";
import { type MenuArea, type MenuItem, menuItems } from "./menu";
import { Meter } from "./meter";
import {
  actionFor,
  type Input,
  keyboard,
  ranges,
  resolveProfile,
  typography,
  useReading,
  type WidgetName,
} from "./profiles";
import ReaderMenuEditor from "./ReaderMenuEditor.vue";
import Player from "./ReaderPlayer.vue";
import ReaderProgress from "./ReaderProgress.vue";
import Studio from "./ReaderStudio.vue";
import Widgets from "./ReaderWidgets.vue";

const props = defineProps<{ book: string; file: string; title: string; backLabel: string }>();

import { lastReader, policy, signal } from "../diagnostics/monitor";

const emit = defineEmits<{ exit: []; reload: [] }>();
const { t, te, locale } = useI18n();
const cloud = useCloud();
const engine = new Engine(props.book, props.file);
const root = ref<HTMLElement>();
const dialog = ref<HTMLDialogElement>();
const preview = shallowRef<HTMLCanvasElement>();
const adapter = shallowRef<Adapter>();
const options = reactive<Settings>({
  layout: "paged",
  rtl: false,
  fit: "screen",
  fitImages: false,
  ignoreBookCss: false,
  enlargeImages: false,
  imageLabel: t("studio.openImage"),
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
let renderedWidth = 0;
let renderedHeight = 0;
let closing = false;
let renderId = 0;
function error(reason: unknown) {
  if (closing || (reason instanceof DOMException && reason.name === "AbortError")) return;
  const code = reason instanceof Error ? reason.message : String(reason);
  const key = `read.errors.${code}`;
  const libraryError = `shelf.errors.${code}`;
  issue.value = t(te(key) ? key : te(libraryError) ? libraryError : "read.errors.invalid");
}
const tracker = new ReadingClock((point, data) => {
  void engine.save(point.anchor, point.fraction, data).catch(error);
});
const marks = ref<Mark[]>([]);
const passage = ref<Passage>();
const markError = ref("");
const current = ref<Anchor>();
let bookmarkRanges: Range[] = [];
const hasPassageBookmark = ref(false);
function updateRibbon() {
  const stage = root.value;
  hasPassageBookmark.value =
    !!stage && !mode.value && bookmarkRanges.some((range) => startsInView(stage, range));
}
function capture() {
  if (!panel.value && root.value && adapter.value?.selection)
    passage.value = selection(root.value, adapter.value.sections);
}
function redraw() {
  if (!root.value || !adapter.value || closing) return;
  const { failed, bookmarks } = paint(root.value, adapter.value.sections, marks.value, props.file);
  bookmarkRanges = bookmarks;
  updateRibbon();
  if (failed.size) {
    diagnostic("anchor");
    markError.value = t("journal.lost");
  }
}
const refreshingMarks = ref(false);
let markRequest = 0;
async function loadMarks() {
  const request = ++markRequest;
  refreshingMarks.value = true;
  try {
    const saved = await activity("marks", { book: props.book });
    if (request !== markRequest || closing) return;
    marks.value = saved;
    markError.value = "";
    redraw();
  } catch {
    if (request === markRequest) markError.value = t("journal.error");
  } finally {
    if (request === markRequest) refreshingMarks.value = false;
  }
}
watch(
  () => cloud.running,
  (running, prior) => {
    if (prior && !running && adapter.value && !closing) void loadMarks();
  },
);
function marksChanged() {
  passage.value = undefined;
  void loadMarks();
  void cloud.trigger("mark");
}
async function goMark(mark: Mark) {
  const n = adapter.value?.sections.findIndex((s) => s.key === mark.anchor.key) ?? -1;
  try {
    if (n < 0 || mark.file !== props.file) throw Error();
    if (!fixed.value) {
      const text = (await engine.blocks(n, engine.controller.signal)).map((b) => b.text).join("\n");
      if (mark.anchor.offset > text.length || !text.startsWith(mark.quote, mark.anchor.offset))
        throw Error();
    }
    pinned = fixed.value ? undefined : mark.anchor.offset || undefined;
    panel.value = "";
    await show(n, mark.anchor);
    if (!issue.value) diagnostic("restored");
    root.value?.focus({ preventScroll: true });
  } catch {
    diagnostic("anchor");
    markError.value = t(mark.file !== props.file ? "journal.other" : "journal.lost");
  }
}
function interact() {
  if (!document.hidden && !closing) tracker.interact();
}
function activityInput(event: Event) {
  if (event.target instanceof Element && event.target.closest("[data-exit]")) return;
  if (event instanceof KeyboardEvent && event.key === "Escape") return;
  interact();
}
function background() {
  if (closing) return;
  record();
  clearTimeout(saveTimer);
  tracker.flush("background");
}
function foreground() {
  if (!closing && !document.hidden) tracker.resume();
}
function flush() {
  clearTimeout(saveTimer);
  if (position && !closing) tracker.flush();
}
function record() {
  if (!viewport || closing || loading.value || !viewport.sheet) return;
  position =
    pinned !== undefined && position && position.key === adapter.value?.sections[index.value]?.key
      ? { ...position }
      : viewport.position();
  if (pinned !== undefined && !fixed.value) position.offset = pinned;

  stats.value = meter.measure(position.offset, elapsed.value);
  fraction.value = viewport.progress(position);
  chapter.value = position.ratio;
  if (!fixed.value && stats.value.words) {
    chapter.value = 1 - stats.value.remaining / stats.value.words;
    fraction.value = (index.value + chapter.value) / total.value;
  }
  page.value = viewport.column + 1;
  pages.value = viewport.columns;
  current.value = position;
  updateRibbon();
  tracker.move({
    anchor: position,
    fraction: fraction.value,
    section: index.value,
    word: stats.value.words - stats.value.remaining,
    fixed: fixed.value,
    mode: mode.value === "rapid" || mode.value === "listen" ? mode.value : options.layout,
  });
  clearTimeout(saveTimer);
  saveTimer = window.setTimeout(flush, mode.value === "rapid" ? 1000 : 300);
}
// Relative turns need the new page's column count and scroll extent. Explicit
// jumps still supersede the pending render and any turns based on it.
let pendingTurns: { by: number; fraction: number }[] = [];
let pendingLayout = false;
async function show(n: number, anchor?: Anchor, end = false) {
  if (!viewport || n < 0 || n >= total.value || closing) return;
  const id = ++renderId;
  pendingTurns = [];
  pendingLayout = false;
  let rendered = false;
  loading.value = true;
  issue.value = "";
  try {
    if (!(await viewport.show(n, anchor, end)) || id !== renderId) return;
    if (!fixed.value) {
      // Fitting illustrations can itself widen the stage. Its columns are already
      // measured at this size, so a second render would discard the focused image.
      clearTimeout(resizeTimer);
      renderedWidth = viewport.root.clientWidth;
      renderedHeight = viewport.root.clientHeight;
      const blocks = await engine.blocks(n, engine.controller.signal);
      if (id !== renderId || closing) return;
      meter.reset(n, blocks);
    }
    index.value = n;
    if (cue) viewport.follow(cue.offset, cue.text.length);
    if (!mode.value) transition();
    target.value = n + 1;
    loading.value = false;
    redraw();
    record();
    rendered = true;
  } catch (e) {
    if (id === renderId) {
      signal("renderFailed");
      bars.value = "visible";
      error(e);
    }
  } finally {
    if (id === renderId) {
      loading.value = false;
      revision.value++;
      const turns = pendingTurns;
      pendingTurns = [];
      if (rendered && !closing) {
        if (pendingLayout) update();
        for (const { by, fraction } of turns) step(by, fraction);
      }
    }
  }
}
function jump(n: number, offset = 0) {
  if (n < 0 || n >= total.value) return;
  pinned = offset || undefined;
  panel.value = "";
  engine.stopSearch();
  void show(n, { key: adapter.value?.sections[n]?.key ?? "", offset, ratio: 0 });
  root.value?.focus({ preventScroll: true });
}
function step(by: number, fraction = 0.9) {
  const selected = window.getSelection();
  if (selected && !selected.isCollapsed && root.value?.contains(selected.anchorNode))
    selected.removeAllRanges();
  if (!viewport || !root.value || closing) return;
  if (loading.value) {
    pendingTurns.push({ by, fraction });
    return;
  }
  pinned = undefined;
  const el = root.value;
  if (viewport.vertical || (fixed.value && el.scrollHeight > el.clientHeight)) {
    if (
      (by > 0 && el.scrollTop + el.clientHeight < el.scrollHeight - 1) ||
      (by < 0 && el.scrollTop > 1)
    ) {
      el.scrollBy(0, by * el.clientHeight * fraction);
      return;
    }
  }
  if (!fixed.value && viewport.column + by >= 0 && viewport.column + by < viewport.columns) {
    viewport.moveColumn(viewport.column + by);
    transition();
    record();
    return;
  }
  const next = index.value + by * viewport.spread;
  if (next < 0 && index.value === 0) return;
  void show(Math.max(0, next), undefined, by < 0);
}
function scroll() {
  if (loading.value || closing || mode.value) return;
  clearTimeout(scrollTimer);
  scrollTimer = window.setTimeout(() => {
    if (!viewport || loading.value || closing || mode.value) return;
    const active = viewport.adjacent();
    if (active !== index.value) {
      pinned = undefined;
      void show(active, viewport.position(active));
    } else record();
  }, 110);
}
function update() {
  if (!adapter.value) return;
  if (loading.value) {
    pendingLayout = true;
    return;
  }
  void show(index.value, position);
}
function resize() {
  clearTimeout(resizeTimer);
  resizeTimer = window.setTimeout(update, 160);
}
function toggle(id: string) {
  cancelTap();
  panel.value = panel.value === id ? "" : id;
  if (!panel.value) root.value?.focus({ preventScroll: true });
  revision.value++;
  if (panel.value !== "find") engine.stopSearch();
}
function menuActions(area: MenuArea) {
  return prefs.data.menu[area].filter((id) => {
    if (id === "find") return adapter.value?.search;
    if (id === "listen" || id === "rapid") return !fixed.value;
    return true;
  });
}
const topActions = computed(() => menuActions("top"));
const sideActions = computed(() => menuActions("side"));
function unavailable(id: MenuItem) {
  return (
    (id === "marks" && !current.value) || ((id === "listen" || id === "rapid") && loading.value)
  );
}
function openMenuItem(id: MenuItem) {
  switch (id) {
    case "full":
      full.value = !full.value;
      break;
    case "focus":
      if (panel.value) toggle(panel.value);
      bars.value = "focus";
      break;
    case "rapid":
    case "listen":
      if (panel.value) toggle(panel.value);
      launch(id);
      break;
    default:
      toggle(id);
  }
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
const prefs = useReading();
const appPrefs = usePreferences();
const format = ref("");
const bookScope = `book-${props.book}`;
const profile = computed(() => resolveProfile(prefs.data, format.value, bookScope));
const controls = computed(() => prefs.data.controls);
const bars = ref<"visible" | "hidden" | "focus">("visible");
watch(
  () => controls.value.hideBars,
  (hide) => {
    bars.value = hide ? "hidden" : "visible";
  },
  { immediate: true },
);
const full = ref(false);
const mode = ref("");
const menuInsets = computed(() => android && full.value && profile.value.systemBarsWithMenus);
const hideSystemBars = computed(
  () =>
    full.value &&
    (!menuInsets.value || bars.value !== "visible" || !!mode.value || !!preview.value),
);
// The toolbar and Escape override the default for this session only.
watch(
  [() => profile.value.screenMode, () => appPrefs.fullscreen],
  ([setting, app]) => {
    full.value = setting === "appScreen" ? app : setting === "fullscreen";
  },
  { immediate: true },
);
const start = ref(0),
  elapsed = ref(0),
  battery = ref<number>();
const meter = new Meter();
const stats = ref({ remaining: 0, words: 0, speed: undefined as number | undefined });

let pinned: number | undefined;
let cue: Cue | undefined;
let device: Device | undefined;
let clock: number | undefined, gamepad: number | undefined;
const stamp = ref(new Date());
const values = computed(() => {
  const w: Partial<Record<WidgetName, string>> = {};
  const fmt = (n: number) => n.toLocaleString(locale.value);
  w.title = props.title;
  w.chapter = names.value[index.value];
  w.position = `${fmt(index.value + 1)} / ${fmt(total.value)}`;
  w.progress = percent(fraction.value);
  w.clock = stamp.value.toLocaleTimeString(locale.value, { hour: "2-digit", minute: "2-digit" });
  w.elapsed = new Date(elapsed.value * 1000).toISOString().slice(11, 19);
  if (battery.value !== undefined) w.battery = percent(battery.value / 100);
  if (fixed.value || options.layout === "paged") {
    w.page = t("read.page", { n: fmt(fixed.value ? index.value + 1 : page.value) });
    w.pages = fmt(fixed.value ? total.value : pages.value);
  }
  if (!fixed.value) {
    w.local = percent(chapter.value);
    const { remaining, words, speed } = stats.value;
    if (words) {
      const mins = (n: number) =>
        `≈ ${fmt(Math.ceil(n / (speed || profile.value.pace)))} ${t("studio.minute")}`;
      w.chapterTime = mins(remaining);
      w.bookTime = mins(remaining + words * (total.value - index.value - 1));
      if (speed) w.speed = `${fmt(speed)} ${t("studio.unit")}`;
    }
  }
  return w;
});
function syncOptions() {
  const p = profile.value;
  Object.assign(options, {
    layout: fixed.value ? p.fixed : p.flow,
    size: p.size,
    fit: p.fit,
    fitImages: p.fitImages && format.value === "EPUB",
    ignoreBookCss: p.ignoreBookCss,
    enlargeImages: p.enlargeImages,
    zoom: p.zoom,
    rtl: p.rtl,
  });
}
const volumeActive = computed(
  () =>
    controls.value.volume &&
    !panel.value &&
    (!mode.value || mode.value === "rapid") &&
    !preview.value,
);
function deviceUpdate() {
  if (!device || closing) return;
  const screen = {
    full: hideSystemBars.value,
    volume: volumeActive.value,
    menuInsets: menuInsets.value && !document.hidden,
  };
  void device.apply(profile.value, screen, !document.hidden).then(() => {
    battery.value = device?.battery.value;
  });
}
function visibility() {
  if (document.hidden) background();
  else foreground();
  deviceUpdate();
}
async function shutdown() {
  clearInterval(clock);
  clearInterval(gamepad);
  clearTimeout(tapTimer);
  window.removeEventListener("volumeUp", volume);
  window.removeEventListener("volumeDown", volume);
  window.removeEventListener("readerResume", deviceUpdate);
  document.removeEventListener("visibilitychange", visibility);
  viewport?.clearGuide();
  mode.value = "";
  return device?.apply(profile.value, { full: appPrefs.fullscreen, volume: false }, false);
}
watch(
  () => [
    profile.value.orientation,
    profile.value.awake,
    controls.value.volume,
    full.value,
    menuInsets.value,
    hideSystemBars.value,
    panel.value,
    mode.value,
    preview.value,
  ],
  deviceUpdate,
);
watch(
  () =>
    JSON.stringify([
      typography(profile.value),
      profile.value.flow,
      profile.value.fixed,
      profile.value.rtl,
      profile.value.zoom,
      profile.value.fit,
      profile.value.fitImages,
      profile.value.ignoreBookCss,
      profile.value.enlargeImages,
      fontReady.value,
    ]),
  () => {
    syncOptions();
    if (viewport && !closing) update();
  },
  { flush: "post" },
);
function transition() {
  const anim = profile.value.transition;
  if (
    anim === "instant" ||
    document.documentElement.classList.contains("reduce") ||
    matchMedia("(prefers-reduced-motion: reduce)").matches
  )
    return;
  viewport?.sheet?.animate(
    [
      { opacity: 0.35, transform: anim === "slide" ? "translateX(12px)" : "none" },
      { opacity: 1, transform: "none" },
    ],
    { duration: 160 },
  );
}
function guide(item: Cue) {
  interact();
  cue = item;
  pinned = item.offset;
  const previousColumn = viewport?.column;
  viewport?.follow(item.offset, item.text.length);
  record();
  if (mode.value === "rapid" && performance.now() - lastSave > 3000) {
    lastSave = performance.now();
    flush();
  }
  return viewport?.column !== previousColumn;
}
let lastSave = 0;
async function turn(n: number) {
  clearTimeout(resizeTimer);
  viewport?.clearGuide();
  cue = undefined;
  pinned = undefined;
  await show(n);
  await nextTick();
  return !closing && index.value === n && !issue.value;
}
function quit() {
  mode.value = "";
  cue = undefined;
  viewport?.clearGuide();
  record();
  flush();
  void nextTick().then(() => root.value?.focus({ preventScroll: true }));
}
function launch(kind: string) {
  if (fixed.value || loading.value) return;
  start.value = position?.offset ?? 0;
  panel.value = "";
  mode.value = kind;
}
function animateControls() {
  let held: number[] = [];
  gamepad = window.setInterval(() => {
    if (
      !controls.value.pad ||
      !document.hasFocus() ||
      document.hidden ||
      panel.value ||
      mode.value ||
      !navigator.getGamepads
    )
      return;
    try {
      const pad = Array.from(navigator.getGamepads()).find((v) => v?.mapping === "standard");
      const pressed = [0, 1, 14, 15].filter((i) => pad?.buttons[i]?.pressed);
      for (const i of pressed)
        if (!held.includes(i))
          act(i === 0 ? "padA" : i === 1 ? "padB" : i === 14 ? "padLeft" : "padRight");
      held = pressed;
    } catch {
      clearInterval(gamepad);
      warn();
      issue.value = t("studio.deviceError");
    }
  }, 80);
}
function volume(e: Event) {
  if (!volumeActive.value || closing || document.hidden) return;
  const up = e.type === "volumeUp";
  if (mode.value === "rapid") adjustReading("wpm", up);
  else act(up ? "volumeUp" : "volumeDown");
}
function adjustReading(field: "size" | "wpm" | "zoom", increase: boolean) {
  const [min, max, increment] = ranges[field];
  const value = profile.value[field] + (increase ? increment : -increment);
  prefs.change(bookScope, { [field]: Math.max(min, Math.min(max, value)) });
}
function act(input: Input) {
  if (!adapter.value || mode.value || panel.value || preview.value || closing || document.hidden)
    return false;
  interact();
  const action = actionFor(input, controls.value, options.rtl);
  switch (action) {
    case "larger":
    case "smaller":
      adjustReading(fixed.value ? "zoom" : "size", action === "larger");
      break;
    case "scrollUp":
    case "scrollDown":
      step(action === "scrollUp" ? -1 : 1, 0.2);
      break;
    case "next":
      step(1);
      break;
    case "prev":
      step(-1);
      break;
    case "nextChapter":
      jump(index.value + 1);
      break;
    case "prevChapter":
      jump(index.value - 1);
      break;
    case "first":
      jump(0);
      break;
    case "last":
      pinned = undefined;
      void show(total.value - 1, undefined, true);
      break;
    case "toggleBars":
    case "focus":
      bars.value = bars.value !== "visible" ? "visible" : action === "focus" ? "focus" : "hidden";
      break;
    case "full":
      full.value = !full.value;
      break;
    case "contents":
    case "layout":
      toggle(action);
      break;
    case "listen":
    case "rapid":
      if (fixed.value) return false;
      launch(action);
      break;
    default:
      return false;
  }
  return true;
}
function openImage(target: EventTarget | null) {
  if (
    !(target instanceof HTMLCanvasElement) ||
    !target.matches("canvas[data-image][aria-haspopup]") ||
    !target.width ||
    !options.enlargeImages ||
    mode.value ||
    panel.value ||
    closing
  )
    return false;
  cancelTap();
  target.focus({ preventScroll: true });
  preview.value = target;
  return true;
}
function imageKey(event: KeyboardEvent) {
  if ((event.key === "Enter" || event.key === " ") && openImage(event.target)) {
    event.preventDefault();
    event.stopPropagation();
  }
}
function key(event: KeyboardEvent) {
  if (
    event.target instanceof HTMLInputElement ||
    event.target instanceof HTMLSelectElement ||
    (event.code === "Space" && event.target instanceof HTMLButtonElement)
  )
    return;
  const input = keyboard(event);
  if (input && event.repeat && loading.value && !panel.value && !mode.value) {
    event.preventDefault();
    return;
  }
  if (input && act(input)) event.preventDefault();
}
let tapTimer: number | undefined;
let tapped: { x: number; y: number; input: Input } | undefined;
function cancelTap() {
  clearTimeout(tapTimer);
  tapped = undefined;
}
let zoomStart = 0,
  distance = 0;
function pinch(e: TouchEvent) {
  if (!fixed.value || !controls.value.pinch || e.touches.length !== 2) return;
  const a = e.touches[0],
    b = e.touches[1];
  if (!a || !b) return;
  const span = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY);
  if (e.type === "touchstart") {
    distance = span;
    zoomStart = profile.value.zoom;
    pointer = undefined;
    cancelTap();
  } else if (distance) {
    if (e.cancelable) e.preventDefault();
    prefs.change(bookScope, {
      zoom: Math.min(4, Math.max(1, Math.round(((zoomStart * span) / distance) * 4) / 4)),
    });
  }
}
function marginPress(event: MouseEvent) {
  // On a double click Chromium selects the nearest word even in empty
  // column padding, swallowing the gesture. Leave actual text selectable.
  if (event.detail > 1 && event.target instanceof Element && event.target.matches(".leaf"))
    event.preventDefault();
}
function mouse(e: MouseEvent) {
  if ((e.button === 1 && act("middle")) || (e.button === 2 && act("secondary"))) e.preventDefault();
}
function cancel() {
  const selected = window.getSelection();
  if (
    !panel.value &&
    selected &&
    !selected.isCollapsed &&
    root.value?.contains(selected.anchorNode)
  ) {
    selected.removeAllRanges();
    root.value.focus({ preventScroll: true });
    return;
  }
  if (mode.value) quit();
  else if (panel.value) toggle(panel.value);
  else if (bars.value !== "visible") bars.value = "visible";
  else if (full.value) full.value = false;
  else void exit();
}
let pointer:
  | { id: number; x: number; y: number; left: number; top: number; target: EventTarget | null }
  | undefined;
function down(event: PointerEvent) {
  if (!root.value || !event.isPrimary || event.button !== 0) return;
  if (!window.getSelection()?.isCollapsed && !panel.value) {
    cancelTap();
    pointer = undefined;
    return;
  }
  pointer = {
    id: event.pointerId,
    target: event.target,
    x: event.clientX,
    y: event.clientY,
    left: root.value.scrollLeft,
    top: root.value.scrollTop,
  };
  if (fixed.value && event.pointerType === "mouse") root.value.setPointerCapture(event.pointerId);
}
function cancelPointer(event: PointerEvent) {
  if (pointer?.id === event.pointerId) pointer = undefined;
}
function move(event: PointerEvent) {
  if (
    !root.value ||
    pointer?.id !== event.pointerId ||
    event.pointerType !== "mouse" ||
    !fixed.value
  )
    return;
  root.value.scrollLeft = pointer.left + pointer.x - event.clientX;
  root.value.scrollTop = pointer.top + pointer.y - event.clientY;
}
function up(event: PointerEvent) {
  if (!root.value || pointer?.id !== event.pointerId) return;
  const dx = event.clientX - pointer.x,
    dy = event.clientY - pointer.y;
  const target = pointer.target;
  pointer = undefined;
  if (!window.getSelection()?.isCollapsed) {
    cancelTap();
    return;
  }
  const overflow = fixed.value && root.value.scrollWidth > root.value.clientWidth + 1;
  if (!overflow && Math.abs(dx) > 55 && Math.abs(dx) > 1.5 * Math.abs(dy))
    act(dx < 0 ? "swipeLeft" : "swipeRight");
  else if (Math.abs(dx) + Math.abs(dy) < 8) {
    if (panel.value) {
      toggle(panel.value);
      return;
    }
    if (openImage(target)) return;
    const at = (event.clientX - root.value.getBoundingClientRect().left) / root.value.clientWidth;
    const edge = controls.value.edge / 100;
    const input = at < edge ? "leftTap" : at > 1 - edge ? "rightTap" : "centerTap";
    // Zoomed pages reserve drags and edge taps for panning. Keep the bars reachable.
    if (overflow && !(input === "centerTap" && controls.value.hideBars)) return;
    if (controls.value.doubleTap === "none") {
      act(input);
      return;
    }
    const previous = tapped;
    cancelTap();
    if (
      previous?.input === input &&
      Math.hypot(event.clientX - previous.x, event.clientY - previous.y) < 32
    ) {
      act("doubleTap");
    } else {
      // A second tap elsewhere confirms the first one as a single tap.
      if (previous) act(previous.input);
      tapped = { x: event.clientX, y: event.clientY, input };
      tapTimer = window.setTimeout(() => {
        tapped = undefined;
        act(input);
      }, 260);
    }
  }
}
let lastWheel = -Infinity;
let lastDelta = 0;
let wheelDelta = 0;
function wheel(e: WheelEvent) {
  if (
    !root.value ||
    e.ctrlKey ||
    viewport?.vertical ||
    root.value.scrollHeight > root.value.clientHeight + 1 ||
    !e.deltaY ||
    Math.abs(e.deltaX) > Math.abs(e.deltaY)
  )
    return;
  const now = performance.now();
  if (now - lastWheel < 280) return;
  if (now - lastDelta > 150 || wheelDelta * e.deltaY < 0) wheelDelta = 0;
  lastDelta = now;
  wheelDelta += e.deltaY;
  if (e.deltaMode === WheelEvent.DOM_DELTA_PIXEL && Math.abs(wheelDelta) < 10) return;
  wheelDelta = 0;
  if (act(e.deltaY > 0 ? "wheelDown" : "wheelUp")) {
    lastWheel = now;
    e.preventDefault();
  }
}
async function exit(reload?: Event | boolean) {
  if (closing) return;
  record();
  tracker.flush("closed");
  snapshot();
  closing = true;
  try {
    await engine.drain();
  } catch {
    closing = false;
    issue.value = t("read.errors.database");
    foreground();
    return;
  }
  viewport?.dispose();
  observer?.disconnect();
  try {
    await shutdown();
    await engine.close();
  } catch {
    issue.value = t("read.errors.database");
    closing = false;
    return;
  }
  dialog.value?.close();
  if (reload === true) {
    signal("reloaded");
    emit("reload");
  } else emit("exit");
}
async function rebuild() {
  if (loading.value || closing) return;
  engine.stopSearch();
  engine.cacheBytes(true);
  await show(index.value, position);
  if (!issue.value) signal("rebuilt");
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
    speech: t(fixed.value ? "studio.noText" : `studio.${voiceState.value}`),
    device: t(android ? "studio.android" : "studio.windows"),
    open: Math.round(engine.openTime),
    render: Math.round(engine.renderTime),
    position: [index.value + 1, total.value, percent(fraction.value)].join(" / "),
    page: fixed.value
      ? `${index.value + 1} / ${total.value}`
      : options.layout === "paged"
        ? `${page.value} / ${pages.value}`
        : t("read.scroll"),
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
function snapshot() {
  if (!policy.value.enabled || !adapter.value) return;
  const m = metrics.value;
  lastReader.value = {
    format: engine.source.info.format,
    adapter: engine.active.name,
    open: engine.openTime,
    render: engine.renderTime,
    position: m.position ?? "",
    page: m.page ?? "",
    cache: engine.cached,
    bytes: engine.cacheBytes(false),
    failures: engine.failures,
    capabilities: [
      ...engine.active.layouts,
      ...(engine.active.search ? ["find"] : []),
      ...(engine.active.selection ? ["select"] : []),
    ],
  };
}
onMounted(async () => {
  dialog.value?.showModal();
  window.addEventListener("pagehide", background);
  cloud.setReader({ exit: () => exit(), drain: () => engine.drain() });
  window.addEventListener("pageshow", foreground);
  if (document.hidden) background();
  try {
    // Give a remote position a chance to arrive without blocking offline reading.
    await Promise.race([
      cloud.trigger("open"),
      new Promise<void>((done) => window.setTimeout(done, 3000)),
    ]);
    if (closing) return;
    const restored = await engine.open();
    if (closing) return;
    adapter.value = engine.active;
    void loadMarks();
    format.value = engine.source.info.format;
    syncOptions();
    pinned = restored.anchor?.offset || undefined;
    index.value = restored.index;
    device = new Device(engine.source.info.token, () => {
      issue.value = t("studio.deviceError");
    });
    deviceUpdate();
    window.addEventListener("volumeUp", volume);
    window.addEventListener("volumeDown", volume);
    window.addEventListener("readerResume", deviceUpdate);
    document.addEventListener("visibilitychange", visibility);
    animateControls();
    clock = window.setInterval(() => {
      if (document.hidden) return;
      tracker.sample();
      elapsed.value++;
      stamp.value = new Date();
      if (elapsed.value % 60 === 0) {
        const batteryWidget = prefs.data.widgets.battery;
        if (
          batteryWidget.zones.length ||
          (prefs.data.overlayEnabled && batteryWidget.overlayZones.length)
        )
          deviceUpdate();
        if (cloud.accounts.some((account) => account.config.enabled)) {
          flush();
          void cloud.trigger("reading");
        }
      }
    }, 1000);
    if (profile.value.family === "imported")
      try {
        await localFont();
      } catch {
        warn();
      }
    await nextTick();
    if (!root.value || closing) return;
    viewport = new Viewport(engine, root.value, options);
    await show(restored.index, restored.anchor ?? undefined);
    if (closing) return;
    renderedHeight = root.value.clientHeight;
    renderedWidth = root.value.clientWidth;
    observer = new ResizeObserver(() => {
      if (!root.value) return;
      if (renderedWidth !== root.value.clientWidth || renderedHeight !== root.value.clientHeight)
        resize();
      renderedWidth = root.value.clientWidth;
      renderedHeight = root.value.clientHeight;
    });
    observer.observe(root.value);
    root.value.focus();
  } catch (e) {
    signal("renderFailed");
    bars.value = "visible";
    error(e);
    loading.value = false;
  }
});
onUnmounted(() => {
  if (!closing) snapshot();
  observer?.disconnect();
  viewport?.dispose();
  clearTimeout(resizeTimer);
  clearTimeout(scrollTimer);
  clearTimeout(tapTimer);
  clearTimeout(saveTimer);
  clearPaint();
  window.removeEventListener("pagehide", background);
  cloud.setReader();
  window.removeEventListener("pageshow", foreground);
  if (!closing) {
    tracker.flush("closed");
    closing = true;
    void shutdown()
      .then(() => engine.close())
      .catch(error);
  }
});
</script>
<template>
  <dialog
    class="reader"
    ref="dialog"
    :aria-label="title"
    v-setting-controls
    @cancel.prevent="cancel"
    @keydown="key"
    @keydown.capture="activityInput"
    @wheel.capture="interact"
    @pointerdown.capture="activityInput"
  >
    <div
      class="reader-shell"
      :class="{
        quiet: !!mode || (bars !== 'visible' && !!adapter),
        'overlay-bars': controls.hideBars && !mode,
        'system-menus': menuInsets && !mode && !preview,
        playing: !!mode,
      }"
      :style="typography(profile)"
    >
      <div class="reader-bar">
        <button type="button" data-exit :aria-label="backLabel" @click="exit">
          <ArrowLeft />
        </button>
        <Widgets row="top" :values="values" />
        <template v-if="adapter">
          <button
            type="button"
            v-for="id in topActions"
            :key="id"
            :data-tip="t(`tips.reader.${id}`)"
            :title="t(menuItems[id].label)"
            :aria-label="t(menuItems[id].label)"
            :aria-pressed="id === 'full' ? full : panel === id"
            :disabled="unavailable(id)"
            @pointerdown="capture"
            @keydown.enter="capture"
            @keydown.space="capture"
            @click="openMenuItem(id)"
          >
            <component :is="menuItems[id].icon" aria-hidden="true" />
          </button>
          <button
            type="button"
            :title="t('read.tools')"
            :aria-label="t('read.tools')"
            :data-tip="t('tips.tools')"
            :aria-pressed="panel === 'tools'"
            @pointerdown="capture"
            @keydown.enter="capture"
            @keydown.space="capture"
            @click="toggle('tools')"
          >
            <Ellipsis aria-hidden="true" />
          </button>
        </template>
      </div>
      <div
        class="reading-area"
        :class="{ paper: !fixed, guided: mode === 'rapid' && profile.rapidMode === 'inText' }"
      >
        <button
          type="button"
          class="restore-ui"
          v-if="bars === 'focus' && !mode"
          :aria-label="t('studio.show')"
          @click="bars = 'visible'"
        >
          <Eye />
        </button>
        <section
          class="reader-surface"
          :aria-label="t('read.content')"
          :inert="!!mode"
          @click="$event.detail === 0 && openImage($event.target)"
          @keydown="imageKey"
          @mousedown="marginPress"
          @auxclick="mouse"
          @contextmenu="controls.secondary !== 'none' && $event.preventDefault()"
          @pointerdown="
            pinned = undefined;
            down($event);
          "
          @pointermove="move"
          @pointerup="up"
          @pointercancel="cancelPointer"
          @wheel="
            pinned = undefined;
            wheel($event);
          "
        >
          <section
            ref="root"
            class="reader-stage"
            tabindex="-1"
            @scroll="scroll"
            @touchstart="pinch"
            @touchmove="pinch"
            :style="{ filter: `brightness(${profile.brightness}%)` }"
          ></section>
        </section>
        <div
          class="veil"
          :style="{
            background: `rgba(255,132,22,${profile.warmth / 300})`,
            boxShadow: `inset 0 0 0 200vmax rgba(0,0,0,${profile.dim / 100})`,
          }"
        ></div>
        <template v-if="prefs.data.overlayEnabled && bars === 'hidden' && !mode && adapter">
          <Widgets row="top" overlay :values="values" />
          <Widgets row="bottom" overlay :values="values" />
        </template>
        <ReaderQuickMarks
          v-if="current && adapter && root && !mode && !panel && !loading && !issue && !preview"
          :root="root"
          :sections="adapter.sections"
          :selectable="adapter.selection"
          :position="current"
          :progress="percent(fraction)"
          :refreshing="refreshingMarks"
          :has-passage-bookmark="hasPassageBookmark"
          :book="book"
          :file="file"
          :marks="marks"
          @interaction="cancelTap"
          @refresh="marksChanged"
          @notebook="
            passage = undefined;
            toggle('marks');
          "
        />
        <Player
          v-if="mode"
          :key="mode"
          :engine="engine"
          :rapid="mode === 'rapid'"
          :section="index"
          :start="start"
          :turn="turn"
          :profile="profile"
          :guide="guide"
          @quit="quit"
          @change="prefs.change(bookScope, $event)"
        />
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
          <Studio v-if="panel === 'layout'" :format="format" :book="book" />
          <Notebook
            v-if="panel === 'marks' && current"
            :book="book"
            :file="file"
            :position="current"
            :passage="passage"
            :selectable="adapter.selection"
            :marks="marks"
            :names="names"
            :keys="adapter.sections.map((s) => s.key)"
            :failure="markError"
            @refresh="marksChanged"
            @jump="goMark"
          />
          <ReaderMenuEditor v-if="panel === 'menu'" />
          <template v-if="panel === 'tools'">
            <button
              v-for="id in sideActions"
              :key="id"
              :data-tip="t(`tips.reader.${id}`)"
              class="reader-tool"
              type="button"
              :disabled="unavailable(id)"
              :aria-pressed="id === 'full' ? full : undefined"
              @click="openMenuItem(id)"
            >
              <component :is="menuItems[id].icon" aria-hidden="true" />
              {{ t(menuItems[id].label) }}
            </button>
            <p v-if="fixed">{{ t("studio.noText") }}</p>
            <button type="button" class="reader-tool" @click="toggle('menu')">
              <ListOrdered aria-hidden="true" />{{ t("read.menu") }}
            </button>
          </template>
          <dl v-if="panel === 'metrics'">
            <template v-for="(v, k) in metrics" :key="k"
              ><dt>{{ t(`read.stats.${k}`) }}</dt>
              <dd>{{ v }}</dd></template
            >
          </dl>
          <div class="row" v-if="panel === 'metrics' && policy.enabled">
            <button type="button" :disabled="loading" @click="rebuild">
              {{ t("dev.rebuild") }}
            </button>
            <button type="button" :disabled="loading" @click="exit(true)">
              {{ t("dev.reload") }}
            </button>
          </div>
        </aside>
      </div>
      <ReaderProgress
        v-if="adapter && prefs.data.progressBar.position !== 'off'"
        v-show="panel !== 'layout' && panel !== 'menu'"
        :settings="prefs.data.progressBar"
        :book="fraction"
        :chapter="chapter"
        :sections="total"
        :fixed="fixed"
        :rtl="options.rtl"
      />
      <div class="reader-footer" v-if="adapter">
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
          <div class="read-status" dir="ltr"><Widgets row="bottom" :values="values" /></div>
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
    <ImageViewer
      v-if="preview"
      :image="preview"
      :source="engine.source"
      :hidden-bars="bars !== 'visible'"
      @show-controls="bars = 'visible'"
      @close="preview = undefined"
      @error="
        engine.failures++;
        signal('renderFailed');
      "
    />
  </dialog>
</template>
