<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  progressPositions,
  useReading,
  type WidgetName,
  type WidgetZone,
  widgetDefault,
  widgetNames,
  widgetZones,
} from "./profiles";

const prefs = useReading();
const { t } = useI18n();
const placements = ["zones", "overlayZones"] as const;
const placement = ref<(typeof placements)[number]>("zones");
const editingProgress = ref(false);
const bar = computed(() => prefs.data.progressBar);
const selected = ref<Record<typeof placement.value, WidgetZone>>({
  zones: "topLeft",
  overlayZones: "topRight",
});
const zone = computed(() => selected.value[placement.value]);
const id = ref<WidgetName>("title");
const w = computed(() => prefs.data.widgets[id.value]);
const counts = computed(() =>
  widgetZones.map((key) => ({
    key,
    count: widgetNames.filter((name) => prefs.data.widgets[name][placement.value].includes(key))
      .length,
  })),
);
function resetStyle() {
  prefs.data.widgets[id.value] = {
    ...widgetDefault(id.value),
    zones: w.value.zones,
    overlayZones: w.value.overlayZones,
  };
}
</script>
<template>
  <fieldset class="widget-placement" :aria-label="t('studio.widgetPlacement')">
    <button
      v-for="target in placements"
      :key="target"
      type="button"
      :aria-pressed="!editingProgress && placement === target"
      @click="
        placement = target;
        editingProgress = false;
      "
    >
      {{ t(`studio.${target}`) }}
    </button>
    <button type="button" :aria-pressed="editingProgress" @click="editingProgress = true">
      {{ t("studio.progressBar") }}
    </button>
  </fieldset>
  <template v-if="editingProgress">
    <label>
      {{ t("studio.barPosition") }}
      <select v-model="bar.position">
        <option v-for="position in progressPositions" :key="position" :value="position">
          {{ t(`studio.barPositions.${position}`) }}
        </option>
      </select>
    </label>
    <template v-if="bar.position !== 'off'">
      <label>
        {{ t("studio.barScope") }}
        <select v-model="bar.scope">
          <option value="book">{{ t("widget.progress") }}</option>
          <option value="chapter">{{ t("widget.local") }}</option>
        </select>
      </label>
      <label v-if="bar.scope === 'book'" class="adjust" :data-tip="t('tips.markers')">
        {{ t("studio.chapterMarkers") }}
        <input type="checkbox" v-model="bar.markers">
      </label>
      <p>{{ t("studio.barHint") }}</p>
    </template>
  </template>
  <template v-else>
    <template v-if="placement === 'overlayZones'">
      <label class="adjust">
        {{ t("studio.widgetOverlay") }}
        <input type="checkbox" v-model="prefs.data.overlayEnabled">
      </label>
      <p v-if="prefs.data.overlayEnabled && !prefs.data.controls.hideBars">
        {{ t("studio.overlayControlsHint") }}
      </p>
      <p v-else>{{ t("studio.overlayHint") }}</p>
    </template>
    <fieldset class="widget-zones" :aria-label="t('studio.widgetZone')">
      <button
        v-for="item in counts"
        :key="item.key"
        type="button"
        :aria-pressed="zone === item.key"
        @click="selected[placement] = item.key"
      >
        {{ t(`studio.${item.key}`) }}
        <span aria-hidden="true">{{ item.count }}</span>
      </button>
    </fieldset>
    <fieldset class="widget-options">
      <legend>{{ t(`studio.${zone}`) }}</legend>
      <div>
        <label v-for="name in widgetNames" :key="name">
          <input type="checkbox" v-model="prefs.data.widgets[name][placement]" :value="zone">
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
      </div>
    </details>
    <p>{{ t("studio.widgetHint") }}</p>
  </template>
</template>
