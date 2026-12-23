<script setup lang="ts">
import { ChartColumnIncreasing } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import BookCover from "../BookCover.vue";
import type { Book } from "../catalog";
import type { Sample, Work } from "./data";
import { duration } from "./format";
import MetricGrid from "./MetricGrid.vue";
import { monthlyTotals, periodReport } from "./period";
import StatisticsShare from "./StatisticsShare.vue";
import type { Summary } from "./statistics";
import YearHighlights from "./YearHighlights.vue";

const props = defineProps<{
  records: Sample[];
  summary: Summary;
  now: Date;
  books?: Work[];
  single?: boolean;
  item?: Book;
  libraryName?: string;
}>();
const emit = defineEmits<{ month: [date: Date] }>();
const { t, locale } = useI18n();
const activeYears = computed(() =>
  [...new Set(Object.keys(props.summary.days).map((day) => Number(day.slice(0, 4))))].sort(
    (a, b) => b - a,
  ),
);
const years = computed(() => {
  const finished =
    props.books?.flatMap((b) =>
      b.completed == null ? [] : [new Date(b.completed).getFullYear()],
    ) ?? [];
  return [...new Set([props.now.getFullYear(), ...activeYears.value, ...finished])].sort(
    (a, b) => b - a,
  );
});
const year = ref(activeYears.value[0] ?? props.now.getFullYear());
const selected = ref<number>();
const limit = ref(12);
const months = computed(() => {
  const values = monthlyTotals(props.summary.days, year.value);
  const peak = Math.max(1, ...values);
  return values.map((time, i) => {
    const date = new Date(year.value, i, 1);
    const name = date.toLocaleDateString(locale.value, { month: "long", year: "numeric" });
    const hours = time / 3600000;
    return {
      name,
      short: date.toLocaleDateString(locale.value, { month: "short" }),
      label: `${name} · ${duration(time, locale.value)}`,
      amount:
        hours > 0 && hours < 0.1
          ? `<${(0.1).toLocaleString(locale.value)}`
          : hours.toLocaleString(locale.value, { maximumFractionDigits: 1 }),
      height: time ? Math.max(3, (100 * time) / peak) : 0,
    };
  });
});
const report = computed(() =>
  periodReport(props.records, props.books ?? [], props.now, year.value, selected.value),
);
function selectMonth(i: number | undefined) {
  selected.value = selected.value === i ? undefined : i;
  emit("month", new Date(year.value, selected.value ?? 0, 1));
}
watch(year, () => selectMonth(undefined));
watch([year, selected], () => {
  limit.value = 12;
});
</script>
<template>
  <div class="review">
    <div class="heading">
      <h3><ChartColumnIncreasing aria-hidden="true" />{{ t("journal.annual") }}</h3>
      <select :aria-label="t('journal.selectYear')" v-model.number="year">
        <option v-for="y in years" :key="y" :value="y">{{ y }}</option>
      </select>
    </div>
    <StatisticsShare
      v-if="summary.total"
      :summary="summary"
      :year="year"
      :month="selected"
      :records="records"
      :books="books"
      :single="single"
      :item="item"
      :library-name="libraryName"
    />
    <p>{{ t("journal.chartHint") }}</p>
    <div class="months">
      <button
        v-for="(month, i) in months"
        type="button"
        :key="i"
        :aria-pressed="selected === i"
        :aria-label="month.label"
        :title="month.label"
        @click="selectMonth(i)"
      >
        <span>{{ month.amount }}</span>
        <span class="track"><i :style="{ height: `${month.height}%` }"></i></span>
        <span>{{ month.short }}</span>
      </button>
    </div>
    <div class="heading">
      <strong aria-live="polite"
        >{{ selected == null ? year : months[selected]?.name }} ·
        {{ duration(report.summary.total, locale)
        }}<span v-if="!single">
          · {{ t("journal.completed") }} {{ report.completed.toLocaleString(locale) }}</span
        ></strong
      >
      <button type="button" v-if="selected != null" class="whole" @click="selectMonth(undefined)">
        {{ t("journal.wholeYear") }}
      </button>
    </div>
    <YearHighlights
      v-if="books"
      :year="year"
      :month="selected"
      :now="now"
      :books="books"
      :records="records"
      :summary="summary"
      :report="report"
    />
    <template v-if="report.summary.total">
      <MetricGrid :summary="report.summary" :single="single" period />
      <small>{{ t("journal.paceHint") }}</small>
      <template v-if="!single && report.ranked.length">
        <h3>{{ t("journal.ranking") }}</h3>
        <ol>
          <li
            v-for="{ book, total, wpm, pagesPerHour } in report.ranked.slice(0, limit)"
            :key="book.id"
          >
            <a :href="`#libraries/${book.library}/${book.id}`" :title="book.title">
              <BookCover
                :book="{ ...book, cover: book.cover ?? null, remoteFile: null }"
                aria-hidden="true"
              />
              <b>{{ book.title }}</b>
              <strong>{{ duration(total, locale) }}</strong>
              <small v-if="wpm != null">{{
                t("journal.wordRate", { n: wpm.toLocaleString(locale) })
              }}</small>
              <small v-if="pagesPerHour != null">{{
                t("journal.pageRate", {
                  n: pagesPerHour.toLocaleString(locale, { maximumFractionDigits: 1 }),
                })
              }}</small>
            </a>
          </li>
          <li v-if="report.ranked.length > limit">
            <button type="button" class="whole" @click="limit += 12">
              {{ t("journal.more") }}
            </button>
          </li>
        </ol>
      </template>
    </template>
    <p v-else>{{ t("journal.noPeriod") }}</p>
  </div>
</template>
<style scoped>
.review {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.75rem;
  container-type: inline-size;
  min-width: 0;
  overflow-wrap: anywhere;
}
.heading,
h3 {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.heading {
  justify-content: space-between;
}
h3 {
  font-size: 1.04rem;
  margin: 0;
}
svg,
strong {
  color: var(--primary);
}
.review select,
.whole {
  font: inherit;
  font-weight: 600;
  color: var(--ink);
  background: var(--surface);
  min-height: var(--tap);
  border: 1px solid var(--line);
  padding: 0.35rem 0.75rem;
  border-radius: var(--radius);
  width: auto;
}
p,
small {
  color: var(--secondary);
  font-size: 0.88rem;
  line-height: 1.45;
  margin: 0;
}
.months {
  display: grid;
  grid-template-columns: repeat(12, minmax(0, 1fr));
  gap: 0.2rem;
}
.months button {
  display: grid;
  justify-items: center;
  gap: 0.35rem;
  padding: 0.45rem 0;
  border-radius: var(--radius);
  font-size: 0.82rem;
  font-variant-numeric: tabular-nums;
  background: transparent;
  color: var(--ink);
  min-width: 0;
}
.months button:hover,
.months button[aria-pressed="true"] {
  background: var(--selected);
}
.months button[aria-pressed="true"] {
  box-shadow: inset 0 0 0 2px var(--primary);
}
.track {
  display: flex;
  align-items: end;
  justify-content: center;
  height: 7rem;
  width: 100%;
  border-bottom: 1px solid var(--line);
}
.track i {
  background: var(--primary);
  width: min(65%, 3rem);
  border-radius: 0.3rem 0.3rem 0 0;
}
@container (width < 35rem) {
  .months {
    grid-template-columns: repeat(6, minmax(0, 1fr));
  }
  .track {
    height: 4rem;
  }
}
@container (width < 17rem) {
  .months {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}
ol {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: 7.5rem;
  overflow: auto;
  gap: 1rem;
  margin: 0;
  list-style: none;
  padding: 0.4rem;
  scroll-snap-type: x proximity;
  scrollbar-width: thin;
}
li {
  scroll-snap-align: start;
}
li a {
  display: grid;
  gap: 0.25rem;
  font-size: 0.9rem;
  color: var(--ink);
}
li .jacket {
  width: 100%;
  margin-bottom: 0.3rem;
}
li b {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
li a:hover b {
  text-decoration: underline;
}
</style>
