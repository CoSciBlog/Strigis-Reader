<script setup lang="ts">
import { RefreshCw } from "@lucide/vue";
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { command, configure, type Entry, logRevision, policy } from "./monitor";

defineProps<{ disabled: boolean }>();
const { t, locale } = useI18n();
const enabled = ref(false);
const days = ref(30);
const saved = ref(false);
const dates = ref<string[]>([]);
const day = ref("");
const entries = ref<Entry[]>([]);
const before = ref<number | null>(null);
const busy = ref(false);
const failed = ref(false);
const opened = ref(false);
watch(
  () => policy.value.retentionDays,
  (n) => {
    enabled.value = !!n;
    days.value = n || 30;
  },
  { immediate: true },
);
watch([logRevision, () => policy.value.enabled], () => {
  entries.value = [];
  if (opened.value) void load("list");
});
function toggle(event: Event) {
  opened.value = (event.target as HTMLDetailsElement).open;
  if (opened.value) void load("list");
}
async function load(action: "save" | "list" | "page" | "older") {
  if (busy.value) return;
  busy.value = true;
  failed.value = false;
  saved.value = false;
  try {
    if (action === "save") {
      await configure({ ...policy.value, retentionDays: enabled.value ? days.value : 0 });
      saved.value = true;
    }
    if (action === "list" || action === "save") {
      dates.value = await command<string[]>("logDays");
      if (!dates.value.includes(day.value)) day.value = dates.value[0] ?? "";
    }
    const offset = action === "older" ? before.value : null;
    entries.value = [];
    before.value = null;
    if (day.value) {
      const page = await command<{ entries: Entry[]; before: number | null }>("logPage", {
        day: day.value,
        before: offset,
      });
      entries.value = page.entries;
      before.value = page.before;
    }
  } catch {
    failed.value = true;
  } finally {
    busy.value = false;
  }
}
</script>
<template>
  <details @toggle="toggle" class="daily">
    <summary>{{ t("dev.daily") }}</summary>
    <div v-if="opened" class="stack">
      <p>{{ t("dev.dailyHint") }}</p>
      <form class="stack" @submit.prevent="load('save')" @input="saved = false">
        <label class="row"
          ><strong>{{ t("dev.expire") }}</strong><input
            type="checkbox"
            v-model="enabled"
            :disabled="disabled || busy"
          ></label
        >
        <label class="row" v-if="enabled"
          >{{ t("dev.days")
          }}<input
            type="number"
            min="1"
            max="3650"
            required
            v-model.number="days"
            :disabled="disabled || busy"
          ></label
        >
        <p v-if="enabled">{{ t("dev.expireHint") }}</p>
        <div>
          <button class="action" type="submit" :disabled="disabled || busy">
            {{ t("tools.save") }}
          </button>
        </div>
        <p role="status" v-if="saved">{{ t("tools.saved") }}</p>
      </form>
      <div class="row">
        <label v-if="dates.length"
          >{{ t("dev.file") }}
          <select v-model="day" :disabled="busy" @change="load('page')">
            <option v-for="date in dates" :key="date" :value="date">{{ date }}.log</option>
          </select>
        </label>
        <button class="chip" type="button" :disabled="busy" @click="load('list')">
          <RefreshCw aria-hidden="true" />{{ t("dev.refreshFiles") }}
        </button>
      </div>
      <p v-if="failed" role="alert">{{ t("diagnosticsError") }}</p>
      <p v-else-if="busy" role="status">{{ t("read.loading") }}</p>
      <p v-else-if="!dates.length">{{ t("dev.noFiles") }}</p>
      <ol v-if="entries.length" :key="day + String(before)" :aria-label="`${day}.log`">
        <li v-for="(row, index) in entries" :key="index">
          <time>{{ new Date(row.at).toLocaleTimeString(locale) }}</time>
          <strong :class="{ warning: row.level === 'error' || row.level === 'warn' }">{{
            t(`dev.levels.${row.level}`)
          }}</strong>
          <code>{{ row.event }}</code>
        </li>
      </ol>
      <button v-if="before" class="chip" type="button" :disabled="busy" @click="load('older')">
        {{ t("dev.older") }}
      </button>
    </div>
  </details>
</template>
<style scoped>
.daily {
  padding-block: var(--row);
}
summary {
  font-weight: 600;
  cursor: pointer;
  min-height: var(--tap);
  align-content: center;
}
.daily ol {
  padding: 0;
  margin: 0;
  max-height: 22rem;
  overflow: auto;
  list-style: none;
}
.daily li {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
  padding: 0.45rem 0;
  border-bottom: 1px solid var(--line);
  font-size: 0.875rem;
  overflow-wrap: anywhere;
}
time {
  font-variant-numeric: tabular-nums;
}
.daily .chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: var(--tap);
  gap: 0.5rem;
  padding: 0.35rem 0.7rem;
  color: var(--primary);
  border: 1px solid var(--line);
  border-radius: var(--radius);
}
.daily .chip:hover {
  background: var(--selected);
}
.daily button:disabled {
  opacity: 0.55;
}
.daily select {
  display: block;
}
.daily input[type="number"] {
  width: 7rem;
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--surface);
  padding-inline: 0.6rem;
}
</style>
