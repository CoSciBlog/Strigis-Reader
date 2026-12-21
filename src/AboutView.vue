<script setup lang="ts">
import { useI18n } from "vue-i18n";
import logo from "../assets/design/logo-01.png";
import projectLicense from "../LICENSE?raw";
import { version } from "../package.json";

const { t } = useI18n();
const texts = import.meta.glob("../docs/licenses/*.txt", {
  query: "?raw",
  import: "default",
  eager: true,
});
</script>
<template>
  <div class="about panel">
    <img :src="logo" :alt="t('app')">
    <strong>{{ t("version") }} {{ version }}</strong>
    <p>{{ t("aboutText") }}</p>
    <p>{{ t("disclosure") }}</p>
    <a class="action" href="#settings/developer">{{ t("diagnostics") }}</a>
    <details>
      <summary>{{ t("license") }} · MIT</summary>
      <pre lang="en" v-text="projectLicense"></pre>
    </details>
    <details>
      <summary>{{ t("notices") }}</summary>
      <details v-for="(text, file) in texts" :key="file">
        <summary>{{ file.split("/").pop()?.replace(".txt", "") }}</summary>
        <pre lang="en">{{text}}</pre>
      </details>
    </details>
  </div>
</template>
