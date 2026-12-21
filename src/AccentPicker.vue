<script setup lang="ts">
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { accents, usePreferences, validAccent } from "./preferences";

const prefs = usePreferences();
const { t } = useI18n();
const draft = ref(prefs.settings.accent);
watch(
  () => prefs.settings.accent,
  (value) => {
    draft.value = value;
  },
);
function edit(event: Event) {
  const value = (event.target as HTMLInputElement).value;
  draft.value = value;
  if (validAccent(value)) prefs.settings.accent = value.toUpperCase();
}
</script>
<template>
  <div class="row">
    <strong id="accent">{{ t("accent") }}</strong>
    <fieldset class="swatches" aria-labelledby="accent">
      <button
        v-for="color in accents"
        :key="color"
        type="button"
        :aria-label="`${t('accent')} ${color}`"
        :aria-pressed="prefs.settings.accent === color"
        @click="
          prefs.settings.accent = color;
          draft = color;
        "
      >
        <span :style="{ backgroundColor: color }"></span>
      </button>
      <div class="custom">
        <input type="color" :value="prefs.settings.accent" :aria-label="t('custom')" @input="edit">
        <input
          type="text"
          spellcheck="false"
          :aria-label="t('hex')"
          :aria-invalid="!validAccent(draft)"
          :value="draft"
          maxlength="7"
          @input="edit"
        >
      </div>
      <p role="alert" v-if="!validAccent(draft)">{{ t("invalidColor") }}</p>
    </fieldset>
  </div>
</template>
