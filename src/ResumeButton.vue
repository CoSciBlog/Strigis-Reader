<script setup lang="ts">
import { BookOpenText } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { ResumeBook } from "./catalog";

const props = defineProps<{ book: ResumeBook }>();
const { t, locale } = useI18n();
const label = computed(() =>
  t("resumeBook", {
    title: props.book.title,
    progress: props.book.progress.toLocaleString(locale.value, { style: "percent" }),
  }),
);
</script>
<template>
  <button
    type="button"
    class="resume-fab"
    :title="label"
    :aria-label="label"
    :data-tip="t('tips.resume')"
  >
    <svg
      aria-hidden="true"
      class="progress-ring"
      viewBox="0 0 56 56"
      fill="none"
      stroke="currentColor"
    >
      <circle cx="28" cy="28" r="23" opacity=".22" />
      <circle
        cx="28"
        cy="28"
        r="23"
        pathLength="100"
        stroke-linecap="round"
        :stroke-dasharray="`${book.progress * 100} 100`"
        transform="rotate(-90 28 28)"
      />
    </svg>
    <BookOpenText aria-hidden="true" />
  </button>
</template>
<style scoped>
.resume-fab {
  position: absolute;
  bottom: calc(100% + var(--fab-gap) + env(safe-area-inset-bottom));
  right: max(var(--fab-gap), env(safe-area-inset-right));
  width: var(--fab-size);
  height: var(--fab-size);
  border-radius: 50%;
  display: grid;
  place-items: center;
  color: var(--surface);
  background: var(--primary);
  box-shadow:
    0 3px 6px #10133526,
    0 6px 16px #10133529;
  transition:
    transform var(--duration),
    box-shadow var(--duration);
}
.resume-fab svg {
  width: 43%;
  height: 43%;
}
.resume-fab .progress-ring {
  position: absolute;
  width: 100%;
  height: 100%;
  stroke-width: 2.5;
}
@media (hover: hover) {
  .resume-fab:hover {
    transform: translateY(-2px);
    box-shadow:
      0 4px 8px #10133530,
      0 8px 20px #10133530;
  }
}
.resume-fab:active {
  transform: scale(0.96);
}
@media (max-width: 41.99rem) {
  .resume-fab {
    bottom: calc(100% + var(--fab-gap));
  }
}
@media (forced-colors: active) {
  .resume-fab {
    border: 2px solid ButtonText;
  }
}
</style>
