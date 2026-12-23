<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  useReading,
  type WidgetName,
  type WidgetZone,
  widgetDefault,
  widgetNames,
  widgetZones,
} from "./profiles";

const prefs = useReading();
const { t } = useI18n();
const zone = ref<WidgetZone>("topLeft");
const id = ref<WidgetName>("title");
const w = computed(() => prefs.data.widgets[id.value]);
const counts = computed(() =>
  widgetZones.map((key) => ({
    key,
    count: widgetNames.filter((name) => prefs.data.widgets[name].zones.includes(key)).length,
  })),
);
function resetStyle() {
  prefs.data.widgets[id.value] = {
    ...widgetDefault(id.value),
    zones: w.value.zones,
    keepVisible: w.value.keepVisible,
  };
}
</script>
<template>
  <fieldset class="widget-zones" :aria-label="t('studio.widgetZone')">
    <button
      v-for="item in counts"
      :key="item.key"
      type="button"
      :aria-pressed="zone === item.key"
      @click="zone = item.key"
    >
      {{ t(`studio.${item.key}`) }}
      <span aria-hidden="true">{{ item.count }}</span>
    </button>
  </fieldset>
  <fieldset class="widget-options">
    <legend>{{ t(`studio.${zone}`) }}</legend>
    <div>
      <label v-for="name in widgetNames" :key="name">
        <input type="checkbox" v-model="prefs.data.widgets[name].zones" :value="zone">
        {{ t(`widget.${name}`) }}
      </label>
    </div>
  </fieldset>
  <details class="widget-style">
    <summary>{{ t("studio.widgetStyle") }}</summary>
    <div>
      <label
        >{{ t("studio.widget")
        }}<select v-model="id">
          <option v-for="name in widgetNames" :key="name" :value="name">
            {{ t(`widget.${name}`) }}
          </option>
        </select></label
      >
      <label class="adjust"
        >{{ t("studio.labels") }}<input type="checkbox" v-model="w.label"></label
      >
      <label
        >{{ t("studio.size") }} · {{ w.size }} px<input
          type="range"
          v-model.number="w.size"
          min="10"
          max="32"
        ></label
      >
      <label
        >{{ t("studio.opacity") }} · {{ w.opacity }}%<input
          type="range"
          v-model.number="w.opacity"
          min="10"
          max="100"
        ></label
      >
      <label class="adjust"
        >{{ t("studio.ink")
        }}<input
          type="color"
          :value="w.color || '#333333'"
          @input="w.color = ($event.target as HTMLInputElement).value"
        ></label
      >
      <button type="button" @click="resetStyle()">
        {{ t("studio.resetWidgetStyle") }}
      </button>
      <label class="adjust">
        {{ t("studio.keepWidget") }}
        <input type="checkbox" v-model="w.keepVisible">
      </label>
    </div>
  </details>
  <p>{{ t("studio.widgetHint") }}</p>
</template>
