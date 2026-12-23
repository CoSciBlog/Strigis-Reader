<script setup lang="ts">
import { ChartNoAxesColumn, Clock, Library } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import type { Session, Work } from "./data";
import { duration } from "./format";
import { breakdown, type Dimension, dimensions, finishDate, habits, typicalTime } from "./insights";

const props = defineProps<{
  records: Session[];
  all: Session[];
  books: Work[];
  now: Date;
  unread: number;
  single: boolean;
  device?: string;
}>();
const { t, locale } = useI18n();
const dimension = ref<Dimension>("genres");
const limit = ref(6);
const upcoming = ref(4);
const hours = ref(8);
watch([dimension, () => props.books], () => {
  limit.value = 6;
  upcoming.value = 4;
});
const time = (ms: number) => duration(ms, locale.value);
const groups = computed(() => breakdown(props.records, props.books, dimension.value, props.now));
const devices = computed(() =>
  [...new Set(props.all.map((s) => s.device).filter((id) => id && id !== props.device))].sort(),
);
function label(value?: string) {
  if (!value) return t("insights.unknown");
  if (dimension.value !== "device") return value;
  if (value === props.device) return t("insights.local");
  const i = devices.value.indexOf(value);
  return i < 0 ? t("insights.unknown") : t("insights.other", { n: i + 1 });
}
const routine = computed(() => {
  const { hours, weekdays } = habits(props.records, props.now);
  return [weekdays, hours].map((values, index) => {
    const max = Math.max(...values);
    const points = values.map((ms, i) => ({
      ms,
      label: index
        ? `${i}:00`
        : new Date(2024, 0, i + 1).toLocaleDateString(locale.value, { weekday: "short" }),
    }));
    return {
      name: index ? "peakHour" : "peakDay",
      points,
      max,
      peak: points.find((p) => p.ms === max),
    };
  });
});
const average = computed(() => typicalTime(props.books, props.records, props.now));
const forecasts = computed(() => {
  const measured = new Set(props.records.filter((s) => s.active > 0).map((s) => s.book));
  return props.books
    .flatMap((b) => {
      const date = finishDate(b, props.now);
      return date && measured.has(b.id) ? [{ id: b.id, title: b.title, date }] : [];
    })
    .sort((a, b) => a.date.getTime() - b.date.getTime());
});
</script>
<template>
  <div class="insights">
    <section class="panel" v-if="records.length">
      <h2><Clock aria-hidden="true" />{{ t("insights.rhythm") }}</h2>
      <div v-for="group in routine" :key="group.name">
        <div class="row">
          <b>{{ t(`insights.${group.name}`) }}</b
          ><strong v-if="group.max">{{ group.peak?.label }} · {{ time(group.max) }}</strong>
        </div>
        <div class="bars">
          <div
            v-for="(point, i) in group.points"
            :key="i"
            :title="point.label + ' · ' + time(point.ms)"
          >
            <i
              :class="{ peak: point.ms === group.max }"
              :style="{ height: (group.max ? (point.ms / group.max) * 100 : 0) + '%' }"
            ></i>
            <small v-if="group.points.length === 7 || i % 4 === 0">{{ point.label }}</small>
          </div>
        </div>
      </div>
    </section>
    <section class="panel" v-if="records.length">
      <div class="row">
        <h2><ChartNoAxesColumn aria-hidden="true" />{{ t("insights.split") }}</h2>
        <select v-model="dimension" :aria-label="t('insights.split')">
          <option v-for="d in dimensions" :key="d" :value="d">{{ t(`insights.${d}`) }}</option>
        </select>
      </div>
      <div class="entry" v-for="r in groups.slice(0, limit)" :key="r.key">
        <div class="row"><b>{{ label(r.label) }}</b><strong>{{ time(r.total) }}</strong></div>
        <small>
          {{ t("journal.activeBooks") }} {{ r.activeBooks }}
          <span v-if="r.wpm != null">
            · {{ t("journal.wordRate", { n: r.wpm.toLocaleString(locale) }) }}</span
          >
          <span v-if="r.pagesPerHour != null">
            ·
            {{
              t("journal.pageRate", {
                n: r.pagesPerHour.toLocaleString(locale, { maximumFractionDigits: 1 }),
              })
            }}</span
          >
        </small>
      </div>
      <button v-if="groups.length > limit" class="chip" type="button" @click="limit += 12">
        {{ t("journal.more") }}
      </button>
      <small>{{ t("insights.splitHint") }}</small>
    </section>
    <section class="panel" v-if="!single || books[0]?.status === 'reading'">
      <h2><Library aria-hidden="true" />{{ t("insights.outlook") }}</h2>
      <template v-if="!single">
        <div class="row">
          <b>{{ t("journal.unread") }}</b><strong>{{ unread.toLocaleString(locale) }}</strong>
        </div>
        <template v-if="unread">
          <div class="row">
            <b>{{ t("insights.estimate") }}</b
            ><strong>{{ time(unread * (average || hours * 3600000)) }}</strong>
          </div>
          <small v-if="average">{{ t("insights.average", { time: time(average) }) }}</small>
          <label v-else
            >{{ t("insights.assumed", { n: hours })
            }}<input type="range" min="1" max="40" v-model.number="hours"></label
          >
        </template>
      </template>
      <b>{{ t("insights.finish") }}</b>
      <div class="row entry" v-for="item in forecasts.slice(0, upcoming)" :key="item.id">
        <span>{{ item.title }}</span
        ><strong>{{ item.date.toLocaleDateString(locale, { dateStyle: "medium" }) }}</strong>
      </div>
      <button v-if="forecasts.length > upcoming" type="button" class="chip" @click="upcoming += 10">
        {{ t("journal.more") }}
      </button>
      <small>{{ t("insights.forecastHint") }}</small>
    </section>
  </div>
</template>
<style scoped>
.insights {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 21rem), 1fr));
  gap: var(--gap);
  align-items: start;
}
.panel {
  display: grid;
  gap: 1rem;
  min-width: 0;
  overflow-wrap: anywhere;
  padding: 1.15rem;
}
.row,
h2 {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.45rem;
  margin: 0;
}
.row {
  justify-content: space-between;
}
h2 {
  font-size: 1.06rem;
}
strong,
svg {
  color: var(--primary);
}
.entry {
  border-top: 1px solid var(--line);
  padding-top: 0.6rem;
}
small,
label {
  color: var(--secondary);
  font-size: 0.87rem;
}
select {
  max-width: 100%;
  font: inherit;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  min-height: var(--tap);
  padding: 0.5rem;
}
input {
  display: block;
  width: 100%;
  min-height: var(--tap);
}
.bars {
  display: flex;
  gap: 3px;
  height: 5rem;
  margin: 0.75rem 0 1.65rem;
}
.bars div {
  position: relative;
  flex: 1;
  display: flex;
  align-items: end;
  justify-content: center;
  background: var(--selected);
  border-radius: 0.25rem;
}
.bars i {
  background: var(--primary);
  opacity: 0.55;
  width: 100%;
  border-radius: 0.25rem;
}
.bars .peak {
  opacity: 1;
}
.bars small {
  position: absolute;
  top: 105%;
  font-size: 0.75rem;
  white-space: nowrap;
}
</style>
