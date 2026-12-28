<script setup lang="ts">
import { Eye, Minus, Plus, X } from "@lucide/vue";
import { nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { imageLimits, paintImage, type Source } from "./types";

const props = defineProps<{ image: HTMLCanvasElement; source: Source; hiddenBars: boolean }>();
const emit = defineEmits<{ close: []; showControls: []; error: [] }>();
const { t, locale } = useI18n();
const dialog = ref<HTMLDialogElement>();
const area = ref<HTMLElement>();
const canvas = ref<HTMLCanvasElement>();
const zoom = ref(1);
const failed = ref(false);
const controller = new AbortController();
const aspect = props.image.width / props.image.height;

async function scale(value: number) {
  const el = area.value;
  if (!el) return;
  const x = (el.scrollLeft + el.clientWidth / 2) / el.scrollWidth;
  const y = (el.scrollTop + el.clientHeight / 2) / el.scrollHeight;
  zoom.value = value;
  await nextTick();
  el.scrollLeft = el.scrollWidth * x - el.clientWidth / 2;
  el.scrollTop = el.scrollHeight * y - el.clientHeight / 2;
}

onMounted(async () => {
  dialog.value?.showModal();
  const target = canvas.value;
  if (!target) return;
  const original = props.image;
  try {
    // Keep an independent copy when a resize replaces the underlying reader page.
    paintImage(target, original, imageLimits.viewer);
    const limit = original.closest(".inline-icon") ? imageLimits.icon : imageLimits.inline;
    if (!original.dataset.page && Math.max(original.width, original.height) >= limit)
      await props.source.drawImage(
        target,
        Number(original.dataset.image),
        controller.signal,
        imageLimits.viewer,
      );
  } catch {
    if (controller.signal.aborted) return;
    failed.value = true;
    emit("error");
  }
});
onBeforeUnmount(() => {
  controller.abort();
  dialog.value?.close();
  if (canvas.value) canvas.value.width = canvas.value.height = 0;
});
</script>
<template>
  <dialog
    ref="dialog"
    class="image-viewer"
    :aria-label="t('studio.imageView')"
    @cancel.stop
    @close.stop="emit('close')"
    @keydown.stop
    @click="($event.target === area || $event.target === dialog) && dialog?.close()"
  >
    <div class="reader-bar">
      <button
        type="button"
        :aria-label="t('studio.zoomOut')"
        :disabled="zoom <= 1"
        @click="scale(zoom - 0.5)"
      >
        <Minus />
      </button>
      <button type="button" :aria-label="t('studio.screen')" @click="scale(1)">
        {{ zoom.toLocaleString(locale, { style: "percent" }) }}
      </button>
      <button
        type="button"
        :aria-label="t('studio.zoomIn')"
        :disabled="zoom >= 4"
        @click="scale(zoom + 0.5)"
      >
        <Plus />
      </button>
      <button
        v-if="hiddenBars"
        type="button"
        :aria-label="t('studio.show')"
        @click="
          emit('showControls');
          dialog?.close();
        "
      >
        <Eye />
      </button>
      <button type="button" :aria-label="t('close')" @click="dialog?.close()"><X /></button>
    </div>
    <section
      ref="area"
      class="image-scroll"
      :tabindex="zoom > 1 ? 0 : undefined"
      :aria-label="t('studio.imageView')"
    >
      <canvas
        ref="canvas"
        role="img"
        :aria-label="image.getAttribute('aria-label') || t('studio.imageView')"
        :style="{ '--scale': zoom, '--aspect': aspect }"
      ></canvas>
    </section>
    <p v-if="failed" role="alert">{{ t("studio.imageError") }}</p>
  </dialog>
</template>
<style scoped>
.image-viewer[open] {
  animation: none;
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  width: 100%;
  height: 100dvh;
  max-width: none;
  max-height: none;
  padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom)
    env(safe-area-inset-left);
  background: #101118;
  border: none;
  border-radius: 0;
}
.reader-bar {
  flex-wrap: wrap;
}
.reader-bar button:nth-child(2) {
  width: auto;
  min-width: 4.5em;
  font-variant-numeric: tabular-nums;
}
.reader-bar button:last-child {
  margin-inline-start: auto;
}
.image-scroll {
  container-type: size;
  overflow: auto;
  overscroll-behavior: contain;
  display: flex;
}
canvas {
  flex: none;
  margin: auto;
  width: calc(min(100cqw, 100cqh * var(--aspect)) * var(--scale));
  height: calc(min(100cqh, 100cqw / var(--aspect)) * var(--scale));
  max-width: none;
  object-fit: contain;
}
p {
  color: white;
  text-align: center;
}
</style>
