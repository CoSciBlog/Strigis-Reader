<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { activity, type Progress, type Status, statuses } from "./data";

const emit = defineEmits<{ finished: [] }>();
const props = defineProps<{ book: string }>();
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
    if (status === "reset") await activity("reset", { book: props.book });
    else if (status) await activity("status", { book: props.book, status });
    progress.value = await activity("progress", { book: props.book });
    confirm.value = false;
    if (status === "finished") emit("finished");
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
        <p>
          {{ t("journal.latest") }} {{ percent(progress.latest) }} · {{ t("journal.furthest") }}
          {{ percent(progress.furthest) }}
        </p>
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
  </div>
</template>
