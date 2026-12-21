<script setup lang="ts">
import { invoke, isTauri } from "@tauri-apps/api/core";
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import logo from "../assets/design/logo-01.png";
import projectLicense from "../LICENSE?raw";
import { repository, version } from "../package.json";
import { bundle } from "../src-tauri/tauri.conf.json";

const { t } = useI18n();
const info = ref<{
  architecture: string;
  runtime: string;
  commit: string | null;
  platform: string;
}>();
const error = ref(false);
const links = {
  repo: repository,
  docs: `${repository}/tree/HEAD/docs`,
  issues: `${repository}/issues`,
};
const native = isTauri();
if (native)
  invoke<typeof info.value>("diagnostics")
    .then((v) => (info.value = v))
    .catch(() => {
      error.value = true;
    });
function open(page: string, event: MouseEvent) {
  if (!native) return;
  event.preventDefault();
  void invoke("project_link", { page }).catch(() => {
    error.value = true;
  });
}
const texts = import.meta.glob("../docs/licenses/*.txt", {
  query: "?raw",
  import: "default",
  eager: true,
});
</script>
<template>
  <div class="about panel">
    <img :src="logo" :alt="t('app')">
    <strong
      >{{ t("version") }} {{ version }} · {{ t("build") }} {{ bundle.android.versionCode }}</strong
    >
    <small v-if="info"
      >{{ info.platform }} · {{ info.architecture }} · {{ info.runtime }} ·
      {{ info.commit ?? t("unavailable") }}</small
    >
    <p>{{ t("aboutText") }}</p>
    <h3>{{ t("project.credits") }}</h3>
    <p>{{ t("project.people") }}</p>
    <p>{{ t("disclosure") }}</p>
    <div class="project-links">
      <a
        v-for="(url, page) in links"
        :key="page"
        :href="url"
        target="_blank"
        rel="noopener noreferrer"
        @click="open(page, $event)"
        >{{ t(`project.${page}`) }} ↗</a
      >
    </div>
    <p class="warning" v-if="error" role="alert">{{ t("tools.errors.failed") }}</p>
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
<style scoped>
.project-links {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: var(--gap);
}
.project-links a {
  color: var(--primary);
  text-decoration: underline;
  min-height: var(--tap);
  display: inline-flex;
  align-items: center;
}
.about small {
  overflow-wrap: anywhere;
}
</style>
