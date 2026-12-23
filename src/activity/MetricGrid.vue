<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { duration } from "./format";
import type { Summary } from "./statistics";

const props = defineProps<{
  summary: Summary;
  inventory?: number;
  completed?: number;
  single?: boolean;
  period?: boolean;
  compact?: boolean;
}>();
const { t, locale } = useI18n();
const entries = computed(() => {
  const values = props.summary;
  const items: { key: string; value: string }[] = [];
  function add(key: string, value: number | null | string) {
    if (value === null) return;
    items.push({
      key,
      value:
        typeof value === "number"
          ? value.toLocaleString(locale.value, { maximumFractionDigits: 1 })
          : value,
    });
  }
  if (props.inventory != null) add("inventory", props.inventory);
  if (!props.single) add("activeBooks", values.activeBooks);
  if (props.completed != null) add("completed", props.completed);
  if (!props.period) add("total", duration(values.total, locale.value));
  add("activeDays", values.activeDays);
  add("dailyAverage", duration(values.dailyAverage, locale.value));
  add("sessions", values.sessions);
  if (!props.compact) add("average", duration(values.average, locale.value));
  if (values.words) add("words", values.words);
  add("wpm", values.wpm);
  if (values.pages) add("pages", values.pages);
  add("secondsPerPage", values.secondsPerPage);
  add("pagesPerHour", values.pagesPerHour);
  return items;
});
</script>
<template>
  <dl
    :tabindex="compact ? 0 : undefined"
    :aria-label="compact ? t('stats') : undefined"
    :class="['metrics', { compact }]"
  >
    <div v-for="item in entries" :key="item.key">
      <dt>{{ t(`journal.${item.key}`) }}</dt>
      <dd>{{ item.value }}</dd>
    </div>
  </dl>
</template>
<style scoped>
.metrics {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, max(8.6rem, 18%)), 1fr));
  gap: 0.6rem;
  margin: 0;
  min-width: 0;
  overflow-wrap: anywhere;
}
.metrics.compact {
  grid-auto-flow: column;
  grid-template-columns: none;
  grid-auto-columns: max(8rem, 31%);
  overflow-x: auto;
  padding-bottom: 0.5rem;
  scrollbar-width: thin;
  scroll-snap-type: x proximity;
}
.metrics div {
  display: flex;
  flex-direction: column-reverse;
  justify-content: flex-end;
  gap: 0.25rem;
  padding: 0.75rem;
  border-radius: var(--radius);
  background: var(--selected);
  scroll-snap-align: start;
}
.metrics dt {
  color: var(--ink);
  font-size: 0.84rem;
  line-height: 1.35;
}
.metrics dd {
  margin: 0;
  color: var(--primary);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  font-size: 1.1rem;
  line-height: 1.3;
}
</style>
