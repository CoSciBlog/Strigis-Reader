<script setup lang="ts">
import { useDirectory } from "../directory";
import TransferStats from "../TransferStats.vue";
import { useLabels } from "./service";

const directory = useDirectory();
const { t, failure } = useLabels();
</script>
<template>
  <article class="job stack" v-for="job in directory.jobs" :key="job.id">
    <strong
      >{{ job.name || t("transfer.auto") }} ·
      {{ directory.libraries.find((l) => l.id === job.library)?.name }}</strong
    >
    <span
      >{{
        job.state === "queued"
          ? t("shelf.downloadQueued", { name: job.name || t("transfer.auto") })
          : job.state === "wifi"
            ? t("transfer.wifiWaiting", { name: job.name || t("transfer.auto") })
            : t(`transfer.${job.state}`)
      }}
      · {{ t("shelf.downloadCount", job.files.length) }}</span
    >
    <p v-if="job.error" class="warning">{{ failure(job.error) }}</p>
    <template v-if="job.state === 'running'">
      <progress
        :max="job.files.length"
        :value="directory.live?.visited ?? 0"
        :aria-label="t('transfer.running')"
      />
      <TransferStats />
    </template>
    <div class="rowbar">
      <button
        class="quiet"
        type="button"
        v-if="job.state === 'paused' || job.state === 'failed'"
        @click="directory.control(job.id, 'resume')"
      >
        {{ t(job.state === "failed" ? "feeds.retry" : "transfer.resume") }}
      </button>
      <button v-else class="quiet" type="button" @click="directory.control(job.id, 'pause')">
        {{ t("transfer.pause") }}
      </button>
      <button class="quiet" type="button" @click="directory.control(job.id, 'cancel')">
        {{ t("cancel") }}
      </button>
    </div>
  </article>
</template>
<style scoped>
.job {
  border-block-start: 1px solid var(--line);
  padding-block: 0.7rem;
}
progress {
  width: 100%;
  accent-color: var(--primary);
}
</style>
