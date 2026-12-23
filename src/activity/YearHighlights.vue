<script setup lang="ts">
import { ChevronLeft, ChevronRight, Sparkles, X } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import type { Sample, Work } from "./data";
import { duration } from "./format";
import { habits, longestRun, yearGrid } from "./insights";
import { periodReport } from "./period";
import type { Summary } from "./statistics";

const props = defineProps<{
  year: number;
  month?: number;
  now: Date;
  records: Sample[];
  books: Work[];
  summary: Summary;
  report: ReturnType<typeof periodReport>;
}>();
const { t, locale } = useI18n();
const time = (ms: number) => duration(ms, locale.value);
const cells = computed(() => {
  const formatter = new Intl.DateTimeFormat(locale.value, { dateStyle: "medium" });
  const zero = time(0);
  return yearGrid(props.summary.days, props.year).map((cell) => ({
    ...cell,
    label: `${formatter.format(cell.date)} · ${cell.time ? time(cell.time) : zero}`,
  }));
});
const focusDay = ref(0);
function move(e: KeyboardEvent, i: number) {
  const step = (
    { ArrowUp: -1, ArrowDown: 1, ArrowRight: 7, ArrowLeft: -7 } as Record<string, number>
  )[e.key];
  if (!step) return;
  e.preventDefault();
  const next = (e.currentTarget as HTMLElement).parentElement?.querySelectorAll("button")[i + step];
  next?.focus();
}
const chosen = ref("");
const dialog = ref<HTMLDialogElement>();
const index = ref(0);
watch(
  () => props.year,
  () => {
    chosen.value = "";
    focusDay.value = 0;
  },
);
const comparison = computed(() => {
  const previous = new Date(props.year, props.month == null ? -12 : props.month - 1, 1);
  const old = periodReport(
    props.records,
    props.books,
    props.now,
    previous.getFullYear(),
    props.month == null ? undefined : previous.getMonth(),
  );
  const diff = props.report.summary.total - old.summary.total;
  return {
    name: previous.toLocaleDateString(locale.value, {
      year: "numeric",
      month: props.month == null ? undefined : "long",
    }),
    time: time(old.summary.total),
    change: (diff > 0 ? "+" : diff < 0 ? "−" : "") + time(Math.abs(diff)),
    completed: old.completed,
  };
});
const slides = computed(() => {
  const end = new Date(Math.min(props.now.getTime(), new Date(props.year + 1, 0, 1).getTime()));
  const { hours, weekdays } = habits(props.records, end, new Date(props.year, 0, 1).getTime());
  const peak = (v: number[]) => v.indexOf(Math.max(...v));
  const { summary: s, ranked, completed } = props.report;
  const best = Object.entries(s.days).sort((a, b) => b[1] - a[1])[0];
  const weekday = new Date(2024, 0, 1 + peak(weekdays)).toLocaleDateString(locale.value, {
    weekday: "long",
  });
  return [
    {
      label: t("journal.total"),
      value: time(s.total),
      note: `${t("journal.activeDays")} · ${s.activeDays}`,
    },
    ...(ranked[0]
      ? [
          {
            label: t("insights.favorite"),
            value: ranked[0].book.title,
            note: time(ranked[0].total),
          },
        ]
      : []),
    {
      label: t("insights.peakDay"),
      value: weekday,
      note: `${t("insights.peakHour")} · ${peak(hours)}:00`,
    },
    ...(best
      ? [
          {
            label: t("insights.best"),
            value: new Date(`${best[0]}T12:00:00`).toLocaleDateString(locale.value, {
              day: "numeric",
              month: "long",
            }),
            note: time(best[1]),
          },
        ]
      : []),
    {
      label: t("insights.longest"),
      value: t("journal.days", { n: longestRun(s.days) }, longestRun(s.days)),
      note: `${t("journal.completed")} · ${completed}`,
    },
  ];
});
const slide = computed(() => slides.value[index.value]);
</script>
<template>
  <div class="compare">
    <div>
      {{ t("insights.previous", { period: comparison.name }) }} · {{ comparison.time }} ·
      {{ t("journal.completed") }} {{ comparison.completed }}
    </div>
    <b>{{ t("insights.change") }} {{ comparison.change }}</b>
  </div>
  <template v-if="month == null">
    <div class="heat-title">
      <strong>{{ t("insights.heat") }} · {{ year }}</strong>
      <button
        v-if="report.summary.total"
        class="chip"
        type="button"
        @click="
          index = 0;
          dialog?.showModal();
        "
      >
        <Sparkles aria-hidden="true" />{{ t("insights.story") }}
      </button>
    </div>
    <div class="scroller">
      <div
        class="heat"
        :style="{ gridTemplateColumns: 'repeat(' + cells.at(-1)?.column + ',1fr)' }"
      >
        <span
          v-for="cell in cells.filter((c) => c.date.getDate() === 1)"
          :key="cell.key"
          :style="{ gridColumn: cell.column + ' / span 3', gridRow: 1 }"
          >{{
            cell.date.toLocaleDateString(locale, { month: "short" })
          }}</span
        >
        <button
          v-for="(cell, i) in cells"
          type="button"
          :key="'day-' + cell.key"
          :tabindex="focusDay === i ? 0 : -1"
          @keydown="move($event, i)"
          @focus="
            focusDay = i;
            chosen = cell.label;
          "
          :style="{ gridColumn: cell.column, gridRow: cell.row + 1 }"
          :data-level="cell.level"
          :aria-label="cell.label"
          :title="cell.label"
          :aria-pressed="chosen === cell.label"
          @click="chosen = cell.label"
        ></button>
      </div>
    </div>
    <div class="heat-title">
      <small aria-live="polite">{{ chosen || t("journal.choose") }}</small>
      <small class="scale">0 <i v-for="i in 5" :key="i" :data-level="i - 1"></i> ≥ 1 h</small>
    </div>
    <dialog ref="dialog" :aria-label="t('insights.story')" :class="'slide-' + index">
      <div class="story" v-if="slide">
        <div class="heat-title">
          <b>{{ t("insights.story") }} · {{ year }}</b
          ><button type="button" :aria-label="t('close')" @click="dialog?.close()"><X /></button>
        </div>
        <div aria-live="polite" class="feature">
          <span>{{ slide.label }}</span><strong>{{ slide.value }}</strong
          ><span>{{ slide.note }}</span>
        </div>
        <div class="heat-title">
          <button
            type="button"
            :aria-label="t('insights.back')"
            :disabled="!index"
            @click="index--"
          >
            <ChevronLeft />
          </button>
          <span>{{ index + 1 }} / {{ slides.length }}</span>
          <button
            type="button"
            :aria-label="t('insights.forward')"
            :disabled="index === slides.length - 1"
            @click="index++"
          >
            <ChevronRight />
          </button>
        </div>
      </div>
    </dialog>
  </template>
</template>
<style scoped>
.heat-title,
.compare,
.scale {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.45rem;
  flex-wrap: wrap;
}
.compare {
  padding: 0.8rem 1rem;
  background: var(--selected);
  border-radius: var(--radius);
  font-size: 0.92rem;
}
.compare b,
.heat-title strong {
  color: var(--primary);
}
.scroller {
  overflow: auto;
  padding: 0.3rem;
  scrollbar-width: thin;
}
.heat {
  display: grid;
  min-width: 42rem;
  gap: 3px;
  grid-template-rows: auto repeat(7, 1fr);
  width: 100%;
  font-size: 0.8rem;
  color: var(--secondary);
}
.heat button,
.scale i {
  padding: 0;
  min-width: 0;
  min-height: 0;
  width: 100%;
  aspect-ratio: 1;
  border: 0;
  border-radius: 20%;
  background: color-mix(in srgb, var(--primary) var(--intensity, 0%), var(--line));
}
.heat button:is(:hover, [aria-pressed="true"]) {
  outline: 2px solid var(--ink);
}
.scale i {
  width: 0.78rem;
}
[data-level="1"] {
  --intensity: 25%;
}
[data-level="2"] {
  --intensity: 50%;
}
[data-level="3"] {
  --intensity: 75%;
}
[data-level="4"] {
  --intensity: 100%;
}
dialog {
  width: min(30rem, 92vw);
  max-height: 90dvh;
  padding: 0;
  border: 0;
  border-radius: 1.6rem;
  overflow: auto;
  background: #362266;
  color: white;
}
.slide-1 {
  background: #005748;
}
.slide-2 {
  background: #922453;
}
.slide-3 {
  background: #254191;
}
.slide-4 {
  background: #642974;
}
.story {
  min-height: min(65dvh, 38rem);
  padding: clamp(1rem, 4vw, 2rem);
  display: grid;
  align-content: space-between;
  gap: 2rem;
  background: repeating-radial-gradient(circle at 110% 0%, transparent 0 32px, #ffffff14 33px 35px);
}
.story .heat-title button {
  display: grid;
  place-items: center;
  background: #ffffff20;
  color: inherit;
  width: var(--tap);
  height: var(--tap);
  border-radius: 50%;
}
.feature {
  display: grid;
  gap: 1rem;
  font-size: 1.2rem;
  overflow-wrap: anywhere;
}
.feature strong {
  font:
    700 clamp(2rem, 7vw, 3.8rem) / 1.08 Georgia,
    serif;
  color: #ffedab;
}
</style>
