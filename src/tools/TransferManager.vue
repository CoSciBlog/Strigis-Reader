<script setup lang="ts">
import { Download, FolderCheck } from "@lucide/vue";
import { onMounted, ref } from "vue";
import type { DownloadPolicy } from "../catalog";
import { useDirectory } from "../directory";
import TransferStats from "../TransferStats.vue";
import { useLabels } from "./service";

const directory = useDirectory();
const { t, bytes, failure } = useLabels();
const draft = ref<DownloadPolicy>();
const busy = ref(false),
  saved = ref(false),
  error = ref("");
const fields = [
  { key: "parallel", min: 1, max: 4 },
  { key: "retries", min: 0, max: 5 },
  { key: "reserve", min: 0, max: 1048576 },
  { key: "days", min: 0, max: 3650 },
  { key: "interval", min: 0, max: 10080 },
] as const;
async function perform(task: () => Promise<void>) {
  busy.value = true;
  error.value = "";
  saved.value = false;
  try {
    await task();
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
  }
}
onMounted(() =>
  perform(async () => {
    await directory.inspectOffline();
    const p = directory.offline?.policy;
    if (!p) return;
    draft.value = {
      ...p,
      limits: Object.fromEntries(directory.libraries.map((l) => [l.id, p.limits[l.id] ?? 0])),
    };
  }),
);
</script>
<template>
  <section class="panel stack manager">
    <h3 class="rowbar"><Download aria-hidden="true" />{{ t("transfer.title") }}</h3>
    <p v-if="directory.network">
      {{ t("transfer.connection") }} · {{ t(`transfer.${directory.network}`) }}
    </p>
    <p v-if="error || directory.issue" class="warning" role="alert">
      {{ error || failure(directory.issue) }}
    </p>
    <p v-if="!directory.jobs.length">{{ t("transfer.empty") }}</p>
    <article class="job stack" v-for="job in directory.jobs" :key="job.id">
      <strong
        >{{ job.name || t("transfer.auto") }} ·
        {{ directory.libraries.find((l) => l.id === job.library)?.name }}</strong
      >
      <span
        >{{
          job.state === "wifi"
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
    <p>{{ t("transfer.resumeHint") }}</p>
    <form
      v-if="draft"
      class="stack"
      @submit.prevent="
        perform(async () => {
          if (draft) {
            await directory.savePolicy(draft);
            saved = true;
          }
        })
      "
    >
      <label class="rowbar"
        ><input type="checkbox" v-model="draft.wifi">{{ t("transfer.wifiOnly") }}</label
      >
      <div class="fields">
        <label v-for="field in fields" :key="field.key"
          >{{ t(`transfer.${field.key}`) }}
          <input
            type="number"
            step="1"
            :min="field.min"
            :max="field.max"
            v-model.number="draft[field.key]"
            required
          ></label
        >
        <label
          >{{ t("transfer.ahead")
          }}<select v-model.number="draft.ahead">
            <option v-for="n in [0, 2, 3]" :key="n" :value="n">{{ n || t("transfer.off") }}</option>
          </select></label
        >
      </div>
      <p>{{ t("transfer.hint") }}</p>
      <h4>{{ t("transfer.limits") }}</h4>
      <div class="fields">
        <label v-for="lib in directory.libraries" :key="lib.id"
          >{{ lib.name }} · {{ bytes(directory.offline?.used[lib.id] ?? 0) }}
          <input
            type="number"
            v-model.number="draft.limits[lib.id]"
            min="0"
            max="1048576"
            required
          ></label
        >
      </div>
      <p>{{ t("transfer.cleanupHint") }}</p>
      <div class="rowbar">
        <button class="action" :disabled="busy" type="submit">{{ t("transfer.save") }}</button>
        <button
          class="quiet"
          :disabled="busy || !!directory.activeScan"
          type="button"
          @click="perform(directory.cleanup)"
        >
          {{ t("transfer.clean") }}
        </button>
        <span v-if="saved" role="status">{{ t("tools.saved") }}</span>
      </div>
    </form>
    <template v-if="directory.offline?.pins.length">
      <h4 class="rowbar"><FolderCheck aria-hidden="true" />{{ t("transfer.pins") }}</h4>
      <div v-for="p in directory.offline.pins" :key="p.source + p.folder" class="rowbar">
        <span
          >{{ directory.libraries.find((l) => l.id === p.library)?.name }} · {{ p.name }}{{
            p.folder
          }}</span
        >
        <button
          class="quiet"
          type="button"
          :disabled="busy"
          @click="perform(() => directory.pin(p.source, p.folder, false))"
        >
          {{ t("transfer.unpin") }}
        </button>
      </div>
    </template>
  </section>
</template>
<style scoped>
.manager {
  overflow-wrap: anywhere;
  min-width: 0;
}
.job {
  border-block-start: 1px solid var(--line);
  padding-block: 0.7rem;
}
progress {
  width: 100%;
  accent-color: var(--primary);
}
</style>
