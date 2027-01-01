<script setup lang="ts">
import { Bookmark, BookmarkPlus, Check, Highlighter, X } from "@lucide/vue";
import { computed, onMounted, onUnmounted, ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import type { Anchor, Section } from "../reader/types";
import { type Passage, selection } from "./anchors";
import { activity, colors, type Mark, newMark } from "./data";

const props = defineProps<{
  root: HTMLElement;
  sections: Section[];
  selectable: boolean;
  position: Anchor;
  progress: string;
  refreshing: boolean;
  hasPassageBookmark: boolean;
  book: string;
  file: string;
  marks: Mark[];
}>();
const emit = defineEmits<{ refresh: []; notebook: []; interaction: [] }>();
const { t } = useI18n();
const passage = shallowRef<Passage>();
const above = ref(false);
const invalid = ref(false);
const saving = ref(false);
const message = ref("");
const failed = ref(false);
let timer: number | undefined;
let frame: number | undefined;

function bookmarkAt(anchor: Anchor, quote = "") {
  return props.marks.find(
    (m) =>
      m.kind === "bookmark" &&
      m.file === props.file &&
      m.anchor.key === anchor.key &&
      m.anchor.offset === anchor.offset &&
      m.quote === quote &&
      (props.selectable || m.anchor.ratio === anchor.ratio),
  );
}
const bookmarked = computed(() => props.hasPassageBookmark || !!bookmarkAt(props.position));
const label = computed(() => {
  if (passage.value) return t("journal.addBookmark");
  return t(bookmarked.value ? "journal.openBookmark" : "journal.addBookmark");
});
function changed() {
  if (frame !== undefined) cancelAnimationFrame(frame);
  const sel = window.getSelection();
  if (!sel?.rangeCount || sel.isCollapsed || !props.root.contains(sel.anchorNode)) {
    passage.value = undefined;
    invalid.value = false;
    return;
  }
  emit("interaction");
  frame = requestAnimationFrame(() => {
    if (sel.isCollapsed || !sel.rangeCount) return;
    const rect = sel.getRangeAt(0).getBoundingClientRect();
    const area = props.root.getBoundingClientRect();
    above.value = rect.top - area.top > area.bottom - rect.bottom;
    passage.value = selection(props.root, props.sections);
    invalid.value = !passage.value;
  });
}
function clear() {
  window.getSelection()?.removeAllRanges();
  passage.value = undefined;
  invalid.value = false;
  props.root.focus({ preventScroll: true });
}
function notify(key: string, error = false) {
  clearTimeout(timer);
  failed.value = error;
  message.value = t(key);
  timer = window.setTimeout(
    () => {
      message.value = "";
    },
    error ? 5500 : 2100,
  );
}
async function save(mark: Mark) {
  if (saving.value) return;
  saving.value = true;
  try {
    await activity("put", { mark });
    emit("refresh");
    clear();
    notify(mark.kind === "bookmark" ? "journal.bookmarked" : "journal.highlighted");
  } catch {
    notify("journal.error", true);
  } finally {
    saving.value = false;
  }
}
function bookmark(selected?: Passage) {
  const anchor = selected?.anchor ?? props.position;
  if (selected ? bookmarkAt(anchor, selected.quote) : bookmarked.value) {
    clear();
    emit("notebook");
    return;
  }
  const mark = newMark(props.book, props.file, "bookmark", anchor, selected?.quote);
  if (!selected) mark.title = props.progress;
  void save(mark);
}
function highlight(color: Mark["color"]) {
  const selected = passage.value;
  if (!selected) return;
  const { anchor, quote } = selected;
  const existing = props.marks.find(
    (m) =>
      m.kind === "highlight" &&
      m.file === props.file &&
      m.anchor.key === anchor.key &&
      m.anchor.offset === anchor.offset &&
      m.quote === quote,
  );
  void save({
    ...(existing ?? newMark(props.book, props.file, "highlight", anchor, quote)),
    color,
  });
}
onMounted(() => {
  if (props.selectable) document.addEventListener("selectionchange", changed);
});
onUnmounted(() => {
  document.removeEventListener("selectionchange", changed);
  clearTimeout(timer);
  if (frame !== undefined) cancelAnimationFrame(frame);
});
</script>

<template>
  <button
    type="button"
    class="bookmark-corner"
    :aria-label="label"
    :title="label"
    :aria-pressed="bookmarked"
    :disabled="saving || refreshing"
    @pointerdown.prevent="emit('interaction')"
    @click="bookmark(passage)"
  >
    <Bookmark aria-hidden="true" :fill="bookmarked ? 'currentColor' : 'var(--paper)'" />
  </button>
  <fieldset
    v-if="passage || invalid"
    class="selection-tools"
    :class="{ above }"
    :aria-label="t('journal.highlight')"
    @pointerdown.prevent
  >
    <template v-if="passage">
      <span class="tool-caption"
        ><Highlighter aria-hidden="true" />{{ t("journal.highlightAction") }}</span
      >
      <div class="swatches">
        <button
          v-for="color in colors"
          :key="color"
          type="button"
          :aria-label="t('journal.highlightWith', { color: t(`journal.${color}`) })"
          :title="t(`journal.${color}`)"
          :disabled="saving || refreshing"
          @click="highlight(color)"
        >
          <span :class="color"></span>
        </button>
        <button
          type="button"
          :disabled="saving || refreshing"
          :aria-label="t('journal.bookmarkSelection')"
          :title="t('journal.bookmarkSelection')"
          @click="bookmark(passage)"
        >
          <BookmarkPlus aria-hidden="true" />
        </button>
        <button type="button" :aria-label="t('cancel')" @click="clear">
          <X aria-hidden="true" />
        </button>
      </div>
    </template>
    <div v-else class="invalid-selection" role="status">
      {{ t("journal.select") }}
      <button type="button" :aria-label="t('cancel')" @click="clear">
        <X aria-hidden="true" />
      </button>
    </div>
  </fieldset>
  <div v-if="message" class="mark-toast" :role="failed ? 'alert' : 'status'">
    <Check v-if="!failed" aria-hidden="true" />{{ message }}
  </div>
</template>

<style scoped>
.reader .bookmark-corner {
  position: absolute;
  top: 0;
  right: 0;
  min-height: 44px;
  width: 44px;
  display: grid;
  place-items: start end;
  padding: 3px 6px 0 0;
  background: transparent;
  color: var(--text);
  opacity: 0.55;
}
.bookmark-corner svg {
  width: 22px;
  height: 26px;
  filter: drop-shadow(0 1px 1px rgb(0 0 0 / 28%));
}
.reader .bookmark-corner:is(:hover, :focus-visible, [aria-pressed="true"]) {
  opacity: 1;
  background: transparent;
  color: #ce304a;
}
.bookmark-corner:where([aria-pressed="true"]) svg {
  stroke: white;
  stroke-width: 1.2;
}
.selection-tools,
.mark-toast {
  position: absolute;
  left: 50%;
  transform: translateX(-50%);
  bottom: 1rem;
  z-index: 1;
  background: var(--surface);
  color: var(--ink);
  border: 1px solid var(--line);
  box-shadow: var(--shadow);
  border-radius: var(--radius);
  width: max-content;
  max-width: calc(100% - 1rem);
  padding: 0.35rem;
  user-select: none;
  min-width: 0;
  margin: 0;
}
.selection-tools.above {
  bottom: auto;
  top: 1rem;
}
.tool-caption,
.invalid-selection,
.mark-toast {
  display: flex;
  align-items: center;
  gap: 0.55rem;
  padding: 0.25rem 0.55rem;
  font-size: 0.9rem;
  font-weight: 600;
}
.tool-caption svg,
.mark-toast svg {
  width: 1.1rem;
  height: 1.1rem;
  color: var(--primary);
  flex: none;
}
.swatches {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
}
.selection-tools button {
  display: grid;
  place-items: center;
  background: transparent;
  width: 44px;
  min-height: 44px;
  padding: 0;
}
.swatches span {
  width: 30px;
  height: 24px;
  border-radius: 0.5rem;
  border: 1px solid rgb(0 0 0 / 14%);
}
.mark-toast {
  pointer-events: none;
  padding: 0.7rem 1rem;
}
.mark-toast[role="alert"] {
  bottom: 45%;
}
</style>
