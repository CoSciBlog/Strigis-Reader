<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import type { Book } from "../catalog";
import BookMarks from "./BookMarks.vue";
import { activity, type Metrics, type Progress, type Status, statuses } from "./data";
import MetricGrid from "./MetricGrid.vue";
import { summarize } from "./statistics";
import YearReview from "./YearReview.vue";

const measurements = shallowRef<Metrics>();
const measuredAt = ref(new Date());
const summary = computed(() => summarize(measurements.value?.sessions ?? [], [], measuredAt.value));
const statsFailed = ref(false);
async function loadStats(event: Event) {
  if (!(event.target as HTMLDetailsElement).open || measurements.value) return;
  statsFailed.value = false;
  try {
    measurements.value = await activity("metrics", { book: props.book.id });
    measuredAt.value = new Date();
  } catch {
    statsFailed.value = true;
  }
}
const emit = defineEmits<{ changed: [] }>();
const props = defineProps<{ book: Book }>();
const { t, locale } = useI18n();
const progress = ref<Progress | null>();
const failed = ref("");
const busy = ref(false);
const confirm = ref(false);
function percent(value: number) {
  return value.toLocaleString(locale.value, { style: "percent", maximumFractionDigits: 1 });
}
async function update(status?: Status | "reset") {
  busy.value = true;
  failed.value = "";
  try {
    if (status === "reset") await activity("reset", { book: props.book.id });
    else if (status) await activity("status", { book: props.book.id, status });
    progress.value = await activity("progress", { book: props.book.id });
    confirm.value = false;
    if (status) emit("changed");
  } catch (e) {
    failed.value = e === "cacheCleanup" ? "journal.cacheCleanup" : "journal.error";
  } finally {
    busy.value = false;
  }
}
onMounted(() => update());
</script>
<template>
  <div class="stack">
    <p v-if="failed" role="alert">{{ t(failed) }}</p>
    <div class="tools" v-if="progress !== undefined">
      <label
        >{{ t("journal.status") }}
        <select
          :value="progress?.status ?? 'unread'"
          :disabled="busy"
          @change="update(($event.target as HTMLSelectElement).value as Status)"
        >
          <option v-for="s in statuses" :key="s" :value="s">{{ t(`journal.${s}`) }}</option>
        </select>
      </label>
      <template v-if="progress">
        <div
          v-if="
            progress.status !== 'unread' &&
            (progress.lastRead != null || progress.furthest > 0 || progress.latest > 0)
          "
          class="reading-progress"
        >
          <div class="tools">
            <strong>{{ t("read.progress") }} {{ percent(progress.latest) }}</strong>
            <small v-if="progress.furthest > progress.latest">
              {{ t("journal.furthest") }} {{ percent(progress.furthest) }}
            </small>
          </div>
          <progress
            :aria-label="t('read.progress')"
            :aria-valuetext="percent(progress.latest)"
            :value="progress.latest"
            max="1"
          ></progress>
        </div>
        <small v-if="progress.lastRead">{{
          new Date(progress.lastRead).toLocaleString(locale)
        }}</small>
        <button type="button" class="chip" v-if="!confirm" @click="confirm = true">
          {{ t("journal.reset") }}
        </button>
        <template v-else>
          <p>{{ t("journal.resetMessage") }}</p>
          <button type="button" class="chip" @click="confirm = false">{{ t("cancel") }}</button>
          <button type="button" class="action" :disabled="busy" @click="update('reset')">
            {{ t("journal.resetNow") }}
          </button>
        </template>
      </template>
    </div>
    <BookMarks :book="book.id" />
    <details @toggle="loadStats" class="book-stats">
      <summary>{{ t("journal.bookStats") }}</summary>
      <p v-if="statsFailed" role="alert">{{ t("journal.error") }}</p>
      <template v-else-if="measurements">
        <div class="stack" v-if="summary.total">
          <strong>{{ t("journal.lifetime") }}</strong>
          <MetricGrid :summary="summary" single />
          <YearReview
            :item="book"
            :records="measurements.sessions"
            :now="measuredAt"
            :summary="summary"
            single
          />
        </div>
        <p v-else>{{ t("journal.noBookTime") }}</p>
      </template>
    </details>
  </div>
</template>
<style scoped>
.book-stats {
  min-width: 0;
}
.book-stats summary {
  cursor: pointer;
  font-weight: 650;
  color: var(--primary);
  padding-block: 0.75rem;
}
.reading-progress {
  flex-basis: 100%;
}
.reading-progress .tools {
  justify-content: space-between;
  gap: 0.1rem 0.5rem;
}
.reading-progress small {
  color: var(--secondary);
}
.reading-progress progress {
  display: block;
  margin-top: 0.2rem;
  height: 0.55rem;
}
</style>
