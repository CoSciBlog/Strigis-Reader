<script setup lang="ts">
import { invoke, isTauri } from "@tauri-apps/api/core";
import { computed, onUnmounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { version } from "../package.json";
import { bundle } from "../src-tauri/tauri.conf.json";
import { activity, type Check } from "./activity/data";
import DeveloperDashboard from "./diagnostics/DeveloperDashboard.vue";
import { policy } from "./diagnostics/monitor";
import { durationParts } from "./format";

interface Diagnostics {
  platform: string;
  architecture: string;
  runtime: string;
  schema: number;
  logLevel: string;
  dataPath: string;
  database: string;
  commit: string | null;
}
const { locale, t } = useI18n();
const native = isTauri();
const details = ref<Diagnostics>();
const error = ref(false);
const report = ref<Check>();
async function check() {
  try {
    report.value = await activity("check", {});
  } catch {
    error.value = true;
  }
}
if (native)
  invoke<Diagnostics>("diagnostics")
    .then((info) => {
      details.value = info;
    })
    .catch(() => {
      error.value = true;
    });
const seconds = ref(performance.now() / 1000);
const timer = window.setInterval(() => {
  seconds.value = performance.now() / 1000;
}, 1000);
onUnmounted(() => window.clearInterval(timer));
const rows = computed(() => {
  const numbers = new Intl.NumberFormat(locale.value);
  const elapsed = durationParts(seconds.value, locale.value)
    .map(({ key, count, value }) => t(key, { count }, value))
    .join(" ");
  const info = details.value;
  return {
    version,
    build: numbers.format(bundle.android.versionCode),
    ...(info && {
      commit: info.commit ?? t("unavailable"),
      architecture: info.architecture,
      platform: info.platform,
      runtime: info.runtime,
      schema: numbers.format(info.schema),
      dataPath: info.dataPath,
      database: info.database,
      logLevel: policy.value.enabled ? t(`dev.levels.${policy.value.level}`) : info.logLevel,
    }),
    session: elapsed,
  };
});
</script>
<template>
  <DeveloperDashboard v-if="native && policy.enabled && details" :basic="rows" />
  <div v-else class="panel report">
    <h3>{{ t("diagnostics") }}</h3>
    <p v-if="error" role="alert">{{ t("diagnosticsError") }}</p>
    <p v-else-if="!native">{{ t("preview") }}</p>
    <p v-else>{{ t("hidden") }}</p>
    <a v-if="native" class="chip" href="#settings/advanced">{{ t("dev.enable") }}</a>
    <dl>
      <div class="row" v-for="(value, key) in rows" :key="key">
        <dt>{{ t(key) }}</dt>
        <dd>{{ value }}</dd>
      </div>
    </dl>
    <button class="chip" type="button" v-if="native" @click="check">
      {{ t("journal.check") }}
    </button>
    <template v-if="report">
      <p role="status">{{ t(report.ok ? "journal.ok" : "journal.bad") }}</p>
      <dl>
        <div class="row" v-for="(n, key) in report.counts" :key="key">
          <dt>{{ t(`journal.${key}`) }}</dt>
          <dd>{{ n.toLocaleString(locale) }}</dd>
        </div>
      </dl>
    </template>
  </div>
</template>
