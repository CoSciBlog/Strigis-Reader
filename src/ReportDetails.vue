<script setup lang="ts">
import { useI18n } from "vue-i18n";
import type { Progress } from "./catalog";

defineProps<{ report: Progress }>();
const { t, te, locale } = useI18n();
const stats = [
  "visited",
  "added",
  "reloaded",
  "unchanged",
  "duplicates",
  "missing",
  "invalid",
  "unsupported",
  "denied",
  "failed",
  "artwork",
] as const;
function reason(code: string) {
  for (const prefix of ["shelf.errors", "read.errors"]) {
    if (te(`${prefix}.${code}`)) return t(`${prefix}.${code}`);
  }
  return t("shelf.errors.io");
}
</script>
<template>
  <div v-if="report.downloadTotal">
    {{
      t("shelf.downloadResult", {
        added: report.added,
        skipped: report.unchanged,
        failed: report.failed,
      })
    }}
  </div>
  <div v-else class="totals">
    <template v-for="key in stats" :key="key">
      <span v-if="report[key] || key === 'visited'">{{
        key === "added" && report.added === 1
          ? t("inbox.oneAdded")
          : t(`shelf.stats.${key}`, { n: (report[key] ?? 0).toLocaleString(locale) })
      }}</span>
    </template>
  </div>
  <div v-if="report.denied">{{ t("shelf.errors.permission") }}</div>
  <div v-if="report.networkError">{{ reason(report.networkError) }}</div>
  <div v-else-if="report.failed">{{ t("shelf.errors.io") }}</div>
  <div v-if="report.invalid">{{ t("shelf.errors.invalid") }}</div>
</template>
<style scoped>
.totals {
  display: flex;
  flex-wrap: wrap;
  gap: 0.12rem 0.9rem;
  font-variant-numeric: tabular-nums;
}
</style>
