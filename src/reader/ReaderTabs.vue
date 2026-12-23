<script lang="ts">
import {
  AudioLines,
  BookUser,
  ChevronLeft,
  ChevronRight,
  Gauge,
  LayoutDashboard,
  Monitor,
  MousePointer2,
  Palette,
  PanelsTopLeft,
  Type,
} from "@lucide/vue";

const icons = {
  layout: PanelsTopLeft,
  type: Type,
  colors: Palette,
  display: Monitor,
  widgets: LayoutDashboard,
  controls: MousePointer2,
  speech: AudioLines,
  rapid: Gauge,
  saved: BookUser,
};
export type ReaderTab = keyof typeof icons;
</script>
<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref, useId, watch } from "vue";
import { useI18n } from "vue-i18n";

const props = defineProps<{ tabs: ReaderTab[] }>();
const active = defineModel<ReaderTab>({ required: true });
const { t } = useI18n();
const id = useId();
const bar = ref<HTMLElement>();
const strip = ref<HTMLElement>();
const visible = ref(3);
const atStart = ref(true);
const atEnd = ref(false);
let observer: ResizeObserver | undefined;

function edges() {
  const el = strip.value;
  if (!el) return;
  atStart.value = el.scrollLeft < 1;
  atEnd.value = el.scrollLeft + el.clientWidth >= el.scrollWidth - 1;
}
function reveal(focus = false) {
  const el = strip.value;
  const button = el?.querySelector<HTMLButtonElement>('[aria-selected="true"]');
  if (!el || !button) return;
  if (focus) button.focus({ preventScroll: true });
  const left = button.offsetLeft;
  const right = left + button.offsetWidth;
  if (left < el.scrollLeft) el.scrollLeft = left;
  else if (right > el.scrollLeft + el.clientWidth) el.scrollLeft = right - el.clientWidth;
  edges();
}
function measure() {
  if (!bar.value) return;
  // Reserve two touch targets only when the full set of labels cannot fit.
  const width = bar.value.clientWidth;
  const label = 5.6 * Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  visible.value =
    width >= props.tabs.length * label
      ? props.tabs.length
      : Math.max(1, Math.floor((width - 88) / label));
  void nextTick().then(() => reveal());
}
function browse(direction: number) {
  const el = strip.value;
  if (el) el.scrollLeft += direction * el.clientWidth;
}
function navigate(event: KeyboardEvent) {
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const last = props.tabs.length - 1;
  const index = props.tabs.indexOf(active.value);
  const target = {
    ArrowLeft: index === 0 ? last : index - 1,
    ArrowRight: index === last ? 0 : index + 1,
    Home: 0,
    End: last,
  }[event.key];
  if (target === undefined) return;
  event.preventDefault();
  event.stopPropagation();
  active.value = props.tabs[target] ?? "layout";
  void nextTick().then(() => reveal(true));
}
onMounted(() => {
  if (!bar.value) return;
  observer = new ResizeObserver(measure);
  observer.observe(bar.value);
  measure();
});
onUnmounted(() => observer?.disconnect());
watch(() => props.tabs, measure, { flush: "post" });
watch(active, () => reveal(), { flush: "post" });
</script>
<template>
  <slot v-if="!tabs.length" />
  <template v-else>
    <div class="reading-tabs" ref="bar">
      <button
        v-if="visible < tabs.length"
        type="button"
        class="browse-tabs"
        tabindex="-1"
        :aria-label="t('studio.previousTabs')"
        :disabled="atStart"
        @click="browse(-1)"
      >
        <ChevronLeft aria-hidden="true" />
      </button>
      <div
        ref="strip"
        role="tablist"
        :aria-label="t('read.layout')"
        :style="{ '--visible-tabs': visible }"
        @scroll="edges"
        @keydown="navigate"
      >
        <button
          v-for="name in tabs"
          :key="name"
          type="button"
          role="tab"
          :id="`${id}-tab-${name}`"
          :aria-controls="`${id}-panel-${name}`"
          :aria-selected="name === active"
          :tabindex="name === active ? 0 : -1"
          @click="active = name"
          @focus="name === active && reveal()"
        >
          <component :is="icons[name]" aria-hidden="true" />
          {{ t(`studio.${name}`) }}
        </button>
      </div>
      <button
        v-if="visible < tabs.length"
        type="button"
        class="browse-tabs"
        tabindex="-1"
        :aria-label="t('studio.nextTabs')"
        :disabled="atEnd"
        @click="browse(1)"
      >
        <ChevronRight aria-hidden="true" />
      </button>
    </div>
    <div
      v-for="name in tabs"
      :key="name"
      :id="`${id}-panel-${name}`"
      role="tabpanel"
      :aria-labelledby="`${id}-tab-${name}`"
      :hidden="name !== active"
      class="reading-tab-page"
    >
      <slot v-if="name === active" />
    </div>
  </template>
</template>
