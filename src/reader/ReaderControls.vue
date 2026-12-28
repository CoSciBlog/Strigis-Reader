<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { android, touchExploration } from "./device";
import {
  actions,
  defaultControls,
  type Input,
  useReading,
  volumePreset,
  volumePresets,
} from "./profiles";
import ReaderMenuEditor from "./ReaderMenuEditor.vue";

const prefs = useReading();
const { t, te } = useI18n();
const groups: Record<string, Input[]> = {
  touch: ["leftTap", "centerTap", "rightTap", "swipeLeft", "swipeRight", "doubleTap"],
  keys: [
    "ArrowLeft",
    "ArrowRight",
    "PageUp",
    "PageDown",
    "Space",
    "Home",
    "End",
    "ShiftLeft",
    "ShiftRight",
    "KeyF",
    "KeyM",
    "KeyT",
    "KeyR",
  ],
  mouse: ["wheelUp", "wheelDown", "middle", "secondary"],
  ...(android ? { volume: ["volumeUp", "volumeDown"] as Input[] } : {}),
  pad: ["padLeft", "padRight", "padA", "padB"],
};
const group = ref("touch");
const preset = computed({
  get: () => volumePreset(prefs.data.controls),
  set(id) {
    const pair = volumePresets.find((item) => item.id === id);
    if (!pair) return;
    prefs.data.controls.volumeUp = pair.volumeUp;
    prefs.data.controls.volumeDown = pair.volumeDown;
  },
});
const taps = ["leftTap", "centerTap", "rightTap"] as const;
</script>
<template>
  <details class="widget-style">
    <summary>{{ t("read.menu") }}</summary>
    <ReaderMenuEditor />
  </details>
  <label
    >{{ t("studio.device")
    }}<select v-model="group">
      <option v-for="(_, k) in groups" :key="k" :value="k">{{ t(`studio.${k}`) }}</option>
    </select></label
  >
  <template v-if="group === 'touch'">
    <label class="adjust" :data-tip="t('tips.hideBars')">
      {{ t("studio.hideBars") }}
      <input type="checkbox" v-model="prefs.data.controls.hideBars" aria-describedby="bars-hint">
    </label>
    <p id="bars-hint">{{ t("studio.hideBarsHint") }}</p>
    <div
      class="zones"
      dir="ltr"
      :style="{
        gridTemplateColumns: `${prefs.data.controls.edge}% 1fr ${prefs.data.controls.edge}%`,
      }"
    >
      <span v-for="k in taps" :key="k">{{
        k === "centerTap" && prefs.data.controls.hideBars
          ? t("act.toggleBars")
          : t(`act.${prefs.data.controls[k]}`)
      }}</span>
    </div>
    <label :data-tip="t('tips.edge')"
      >{{ t("studio.edge") }} · {{ prefs.data.controls.edge }}%<input
        type="range"
        v-model.number="prefs.data.controls.edge"
        min="10"
        max="40"
      ></label
    >
    <label class="adjust"
      >{{ t("studio.pinch") }}<input type="checkbox" v-model="prefs.data.controls.pinch"></label
    >
  </template>
  <label class="adjust" v-if="group === 'pad' || group === 'volume'"
    >{{ t("studio.enable") }}<input type="checkbox" v-model="prefs.data.controls[group]"></label
  >
  <template v-if="group === 'volume'">
    <label class="adjust" :data-tip="t('tips.volume')">
      {{ t("studio.volumePreset") }}
      <select v-model="preset" :disabled="!prefs.data.controls.volume">
        <option v-if="preset === 'custom'" value="custom" disabled>
          {{ t("studio.volumeModes.custom") }}
        </option>
        <option v-for="pair in volumePresets" :key="pair.id" :value="pair.id">
          {{ t(`studio.volumeModes.${pair.id}`) }}
        </option>
      </select>
    </label>
    <p v-if="touchExploration" role="status">{{ t("studio.volumeReserved") }}</p>
    <p>{{ t("studio.volumeHint") }}</p>
  </template>
  <label v-for="key in groups[group]" :key="key" class="adjust"
    >{{ te(`input.${key}`) ? t(`input.${key}`) : key.replace(/^Key/, "")
    }}<select v-if="key === 'centerTap' && prefs.data.controls.hideBars" disabled>
      <option>{{ t("act.toggleBars") }}</option>
    </select>
    <select
      v-else
      v-model="prefs.data.controls[key]"
      :disabled="group === 'volume' && !prefs.data.controls.volume"
    >
      <option v-for="a in actions" :key="a" :value="a">{{ t(`act.${a}`) }}</option>
    </select></label
  >
  <button type="button" @click="prefs.data.controls = { ...defaultControls }">
    {{ t("studio.resetKeys") }}
  </button>
</template>
