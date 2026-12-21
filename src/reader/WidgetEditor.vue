<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  aligns,
  places,
  useReading,
  type WidgetName,
  widgetDefault,
  widgetNames,
} from "./profiles";

const prefs = useReading();
const { t } = useI18n();
const id = ref<WidgetName>("title");
const w = computed(() => prefs.data.widgets[id.value]);
</script>
<template>
  <label
    >{{ t("studio.widget")
    }}<select v-model="id">
      <option v-for="name in widgetNames" :key="name" :value="name">
        {{ t(`widget.${name}`) }}
      </option>
    </select></label
  >
  <label class="adjust">{{ t("studio.visible") }}<input type="checkbox" v-model="w.visible"></label>
  <label
    >{{ t("studio.place")
    }}<select v-model="w.place">
      <option v-for="v in places" :key="v" :value="v">{{ t(`studio.${v}`) }}</option>
    </select></label
  >
  <label
    >{{ t("studio.align")
    }}<select v-model="w.align">
      <option v-for="v in aligns" :key="v" :value="v">{{ t(`studio.${v}`) }}</option>
    </select></label
  >
  <label class="adjust">{{ t("studio.labels") }}<input type="checkbox" v-model="w.label"></label>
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
  <button type="button" @click="prefs.data.widgets[id] = widgetDefault(id)">
    {{ t("studio.resetWidget") }}
  </button>
  <p>{{ t("studio.widgetHint") }}</p>
</template>
