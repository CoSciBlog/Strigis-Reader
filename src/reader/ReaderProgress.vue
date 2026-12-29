<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { ProgressBarSettings } from "./profiles";

const props = defineProps<{
  settings: ProgressBarSettings;
  book: number;
  chapter: number;
  sections: number;
  fixed: boolean;
  rtl: boolean;
}>();
const { t } = useI18n();
const local = computed(() => !props.fixed && props.settings.scope === "chapter");
const vertical = computed(() => ["left", "right"].includes(props.settings.position));
const value = computed(() => Math.min(1, Math.max(0, local.value ? props.chapter : props.book)));
// ReaderView weights each navigation section equally in book progress.
const markers = computed(
  () => !local.value && !props.fixed && props.settings.markers && props.sections > 1,
);
</script>

<template>
  <div
    class="reading-progress"
    :data-position="settings.position"
    :class="{ vertical, reverse: rtl && !vertical }"
    role="progressbar"
    :aria-label="t(local ? 'widget.local' : 'widget.progress')"
    :aria-valuenow="Number((value * 100).toFixed(1))"
    :style="{ '--fraction': value }"
  >
    <span v-if="markers" class="chapter-markers" :style="{ '--interval': `${100 / sections}%` }" />
  </div>
</template>

<style scoped>
.reading-progress {
  --direction: to right;
  height: 4px;
  z-index: 3;
  pointer-events: none;
  background: var(--line);
  overflow: hidden;
}
.reading-progress[data-position="footer"] {
  grid-area: 3 / 1;
  align-self: start;
  height: 0.18rem;
}
.quiet .reading-progress[data-position="footer"] {
  align-self: end;
}
.playing .reading-progress[data-position="footer"] {
  display: none;
}
.reading-progress:not([data-position="footer"]) {
  position: absolute;
  inset: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom)
    env(safe-area-inset-left);
}
.system-menus:not(.quiet) .reading-progress {
  margin-left: var(--android-left, 0px);
  margin-right: var(--android-right, 0px);
}
.system-menus:not(.quiet) .reading-progress:not([data-position="footer"]) {
  margin-top: var(--android-top, 0px);
  margin-bottom: var(--android-bottom, 0px);
}
.reading-progress[data-position="bottom"] {
  top: auto;
}
.reading-progress[data-position="right"] {
  left: auto;
}
.reading-progress.vertical {
  --direction: to bottom;
  width: 4px;
  height: auto;
}
.reading-progress::before {
  content: "";
  display: block;
  height: 100%;
  background: var(--primary);
  transform-origin: top left;
  transform: scaleX(var(--fraction));
}
.vertical::before {
  transform: scaleY(var(--fraction));
}
.reverse {
  transform: scaleX(-1);
}
/* A single paint layer keeps long books out of the DOM. */
.chapter-markers {
  display: block;
  height: 100%;
  transform: translateY(-100%);
  background: repeating-linear-gradient(
    var(--direction),
    transparent 0 calc(var(--interval) - min(2px, var(--interval) / 3)),
    var(--ink) 0 var(--interval)
  );
  clip-path: inset(0 2px 0 0);
}
.vertical .chapter-markers {
  clip-path: inset(0 0 2px 0);
}
</style>
