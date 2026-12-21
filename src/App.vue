<script setup lang="ts">
import { watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import logo from "../assets/design/logo-01.png";
import { version } from "../package.json";
import { languages, themes, usePreferences } from "./preferences";

const preferences = usePreferences();
const { locale, t } = useI18n();
watchEffect(() => {
  locale.value = preferences.language;
  document.documentElement.lang = preferences.language;
  document.documentElement.dataset.theme = preferences.theme;
});
</script>
<template>
  <main>
    <h1><img :src="logo" alt="Strigis Reader"></h1>
    <p class="version">{{ version }}</p>
    <div class="row">
      <span id="language">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="12" cy="12" r="10" />
          <ellipse cx="12" cy="12" rx="4.4" ry="10" />
          <path d="M2 12h20M4 6q8 3 16 0M4 18q8-3 16 0" />
        </svg>
        {{ t("language") }}
      </span>
      <div role="radiogroup" aria-labelledby="language">
        <label v-for="(name, code) in languages" :key="code" :lang="code">
          <input v-model="preferences.language" type="radio" name="language" :value="code">
          <span>{{ name }}</span>
        </label>
      </div>
    </div>
    <div class="row">
      <span id="theme">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 22A10 10 0 1 1 22 12c0 3-2 4-5 4h-2a2 2 0 0 0-1.6 3.2Q15 22 12 22Z" />
          <circle cx="6" cy="12" r="1" />
          <circle cx="9" cy="7" r="1" />
          <circle cx="14" cy="6.5" r="1" />
          <circle cx="18" cy="10" r="1" />
        </svg>
        {{ t("theme") }}
      </span>
      <div role="radiogroup" aria-labelledby="theme">
        <label v-for="theme in themes" :key="theme">
          <input v-model="preferences.theme" type="radio" name="theme" :value="theme">
          <span>{{ t(theme) }}</span>
        </label>
      </div>
    </div>
    <p v-if="preferences.storageError" role="alert">{{ t("storageError") }}</p>
  </main>
</template>
