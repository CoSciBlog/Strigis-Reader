<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { aligns, useReading, type WidgetName, widgetNames } from "./profiles";

const props = defineProps<{ place: string; values: Partial<Record<WidgetName, string>> }>();
const prefs = useReading();
const { t } = useI18n();
const widgets = computed(() =>
  widgetNames
    .map((id) => ({ id, ...prefs.data.widgets[id], value: props.values[id] }))
    .filter((w) => w.visible && w.place === props.place && w.value),
);
</script>
<template>
  <div v-if="widgets.length" class="widget-row" :class="place">
    <div v-for="align in aligns" :key="align" :class="align">
      <span
        v-for="w in widgets.filter((v) => v.align === align)"
        :key="w.id"
        :data-widget="w.id"
        :style="{ fontSize: `${w.size}px`, opacity: w.opacity / 100, color: w.color || undefined }"
        :title="t(`widget.${w.id}`)"
      >
        <template v-if="w.label">{{ t(`widget.${w.id}`) }} · </template>{{ w.value }}
      </span>
    </div>
  </div>
</template>
