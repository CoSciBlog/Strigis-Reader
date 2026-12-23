<script setup lang="ts">
import { invoke, isTauri } from "@tauri-apps/api/core";
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import logo from "../assets/design/logo-01.png";
import projectCredits from "../CREDITS.md?raw";
import inventory from "../docs/dependencies.csv?raw";
import projectLicense from "../LICENSE?raw";
import { repository, version } from "../package.json";
import { bundle } from "../src-tauri/tauri.conf.json";
import credits from "../THIRD_PARTY_NOTICES.md?raw";
import UpdatePanel from "./UpdatePanel.vue";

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
// The distribution pipeline generates an additional license collection from
// the locked dependency caches. Ordinary dev builds retain the checked-in texts.
const additional = Object.values(
  import.meta.glob<string>("./generated/NOTICES.txt", { query: "?raw", import: "default" }),
)[0];
const notices = ref("");
async function loadNotices(e: Event) {
  if (!(e.target as HTMLDetailsElement).open || !additional || notices.value) return;
  try {
    notices.value = await additional();
  } catch {
    error.value = true;
  }
}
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
    <UpdatePanel />
    <p>{{ t("aboutText") }}</p>
    <h2>{{ t("project.credits") }}</h2>
    <p>{{ t("project.people") }}</p>
    <p>{{ t("disclosure") }}</p>
    <details>
      <summary>CREDITS.md</summary>
      <pre lang="en" v-text="projectCredits"></pre>
    </details>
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
    <a class="action" href="#settings/advanced">{{ t("diagnostics") }}</a>
    <details>
      <summary>{{ t("license") }} · MIT</summary>
      <pre lang="en" v-text="projectLicense"></pre>
    </details>
    <details>
      <summary>{{ t("notices") }}</summary>
      <details>
        <summary>THIRD_PARTY_NOTICES.md</summary>
        <pre lang="en" v-text="credits"></pre>
      </details>
      <details>
        <summary>dependencies.csv</summary>
        <pre lang="en" v-text="inventory"></pre>
      </details>
      <details v-if="additional" @toggle="loadNotices">
        <summary>NOTICES.txt</summary>
        <pre lang="en" v-text="notices"></pre>
      </details>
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
