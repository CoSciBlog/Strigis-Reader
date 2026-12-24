<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { useReading, type WidgetName, widgetNames, widgetRows } from "./profiles";

const props = defineProps<{
  row: keyof typeof widgetRows;
  overlay?: boolean;
  values: Partial<Record<WidgetName, string>>;
}>();
const prefs = useReading();
const { t } = useI18n();
const overlayOrder: WidgetName[] = [
  "battery",
  "clock",
  ...widgetNames.filter((id) => id !== "battery" && id !== "clock"),
];
const columns = computed(() =>
  widgetRows[props.row].map((zone) => {
    const ids = (props.overlay ? overlayOrder : widgetNames).filter((id) => {
      const widget = prefs.data.widgets[id];
      const zones = props.overlay ? widget.overlayZones : widget.zones;
      return props.values[id] && zones.includes(zone);
    });
    return {
      zone,
      widgets: ids.map((id) => {
        const widget = prefs.data.widgets[id];
        const together = id === "pages" && !widget.label && ids.includes("page");
        return {
          id,
          ...widget,
          together,
          value: together ? `/ ${props.values[id]}` : props.values[id],
        };
      }),
    };
  }),
);
const occupied = computed(() => columns.value.filter((column) => column.widgets.length));
const wide = computed(() =>
  occupied.value.some(({ zone }) => zone !== (props.row === "top" ? "topLeft" : "bottomCenter")),
);
</script>
<template>
  <div
    v-if="occupied.length"
    class="widget-row"
    dir="ltr"
    :data-widget-row="row"
    :class="{ overlay, wide, single: occupied.length === 1 }"
  >
    <div v-for="column in columns" :key="column.zone" :data-zone="column.zone">
      <span
        v-for="w in column.widgets"
        :key="w.id"
        :data-widget="w.id"
        :class="{ together: w.together }"
        dir="auto"
        :style="{ fontSize: `${w.size}px`, opacity: w.opacity / 100, color: w.color || undefined }"
        :title="t(`widget.${w.id}`)"
      >
        <template v-if="w.label">{{ t(`widget.${w.id}`) }} · </template>{{ w.value }}
      </span>
    </div>
  </div>
</template>
