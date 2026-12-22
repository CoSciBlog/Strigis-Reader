<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import type { Source, Visual } from "./types";

const props = defineProps<{ visual: Visual; source: Source }>();
const emit = defineEmits<{ ready: []; failure: [] }>();
const { t } = useI18n();
const canvas = ref<HTMLCanvasElement>();
const failed = ref(false);
const controller = new AbortController();
onBeforeUnmount(() => controller.abort());
onMounted(async () => {
  const { signal } = controller;
  if (props.visual.kind === "image" && canvas.value) {
    try {
      await props.source.drawImage(canvas.value, props.visual.index, signal, 2048);
    } catch {
      if (!signal.aborted) {
        failed.value = true;
        emit("failure");
      }
      return;
    }
  }
  if (!signal.aborted) emit("ready");
});
</script>
<template>
  <div class="rapid-visual">
    <template v-if="visual.kind === 'image'">
      <p v-if="failed" role="alert">{{ t("studio.visualError") }} {{ visual.alt }}</p>
      <canvas
        v-else
        ref="canvas"
        role="img"
        :aria-label="visual.alt || t('studio.visualImage')"
      ></canvas>
    </template>
    <pre v-else-if="visual.kind === 'pre'">{{ visual.text }}</pre>
    <table v-else>
      <caption v-if="visual.caption">
        {{ visual.caption }}
      </caption>
      <tbody>
        <tr v-for="(row, r) in visual.rows" :key="r">
          <component
            v-for="(cell, c) in row"
            :key="c"
            :is="cell.header ? 'th' : 'td'"
            :colspan="cell.columns"
            :rowspan="cell.rows"
            >{{
              cell.text
            }}</component
          >
        </tr>
      </tbody>
    </table>
  </div>
</template>
<style scoped>
.rapid-visual {
  flex: 1;
  min-height: 0;
  display: flex;
  overflow: auto;
  overscroll-behavior: contain;
  font-size: clamp(1rem, 2.2vw, 1.5rem);
  line-height: 1.5;
}
.rapid-visual > * {
  margin: auto;
  flex: none;
}
canvas {
  width: 100%;
  height: 100%;
  object-fit: contain;
}
table {
  border-collapse: collapse;
  max-width: 64rem;
}
caption {
  font-weight: 650;
  padding-bottom: 0.8em;
}
td,
th {
  border: 1px solid color-mix(in srgb, currentColor 32%, transparent);
  padding: 0.5em 0.8em;
  text-align: start;
  overflow-wrap: break-word;
  min-width: 5em;
}
th {
  background: color-mix(in srgb, currentColor 12%, transparent);
}
</style>
