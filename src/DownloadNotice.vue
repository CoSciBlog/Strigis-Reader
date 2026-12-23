<script setup lang="ts">
import { Download, X } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { Progress } from "./catalog";
import { useDirectory } from "./directory";
import TransferStats from "./TransferStats.vue";

const props = defineProps<{ report?: Progress }>();
const emit = defineEmits<{ close: []; error: [error: unknown] }>();
const directory = useDirectory();
const { t, te, locale } = useI18n();
const report = computed(() => (props.report?.downloadTotal ? props.report : undefined));
const title = computed(() => {
  const result = report.value;
  if (!result || result.busy) return "shelf.downloadActive";
  if (result.cancelled) return "shelf.downloadStopped";
  return result.failed ? "shelf.downloadPartial" : "shelf.downloadDone";
});
const errorKey = computed(() => {
  const code = report.value?.networkError;
  if (te(`shelf.errors.${code}`)) return `shelf.errors.${code}`;
  if (te(`read.errors.${code}`)) return `read.errors.${code}`;
  return "shelf.errors.io";
});
</script>
<template>
  <div
    v-if="directory.queuedDownload && !directory.currentJob"
    class="tools panel notice"
    role="status"
  >
    <Download aria-hidden="true" />
    <span class="grow">{{
      t(
        directory.queuedDownload.state === "wifi" ? "transfer.wifiWaiting" : "shelf.downloadQueued",
        {
          name: directory.queuedDownload.name || t("transfer.auto"),
        },
      )
    }}</span>
    <a class="chip" href="#settings/storage">{{ t("transfer.title") }}</a>
    <button
      class="chip"
      type="button"
      @click="directory.control(directory.queuedDownload.id, 'cancel')"
    >
      {{ t("cancel") }}
    </button>
  </div>
  <div v-else-if="report || directory.currentJob" class="panel notice stack" role="status">
    <div class="tools">
      <Download aria-hidden="true" />
      <strong class="grow"
        >{{ t(title)
        }}<template v-if="directory.downloadName"> · {{ directory.downloadName }}</template></strong
      >
      <span v-if="report"
        >{{ report.visited.toLocaleString(locale) }} /
        {{ report.downloadTotal?.toLocaleString(locale) }}</span
      >
      <button
        v-if="directory.currentJob"
        class="chip"
        type="button"
        @click="directory.control(directory.currentJob.id, 'pause')"
      >
        {{ t("transfer.pause") }}
      </button>
      <button
        v-if="directory.currentJob"
        class="chip"
        type="button"
        @click="directory.control(directory.currentJob.id, 'cancel')"
      >
        {{ t("cancel") }}
      </button>
      <button
        v-else-if="report"
        class="chip"
        type="button"
        :aria-label="t('close')"
        @click="emit('close')"
      >
        <X />
      </button>
    </div>
    <TransferStats />
    <a v-if="directory.jobs.length" href="#settings/storage"
      >{{ t("transfer.title") }} ({{ directory.jobs.length }})</a
    >
    <progress
      v-if="report?.busy"
      :aria-label="t(title)"
      :max="report.downloadTotal"
      :value="report.visited"
    ></progress>
    <span v-if="report">{{
      t("shelf.downloadResult", {
        added: report.added,
        skipped: report.unchanged,
        failed: report.failed,
      })
    }}</span>
    <span v-if="report?.networkError" class="warning">{{ t(errorKey) }}</span>
  </div>
</template>
<style scoped>
.notice {
  overflow-wrap: anywhere;
}
progress {
  width: 100%;
  accent-color: var(--primary);
}
</style>
