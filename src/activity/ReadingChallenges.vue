<script setup lang="ts">
import { Award, Plus, Trash2, Trophy } from "@lucide/vue";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { loadChallenges, storeChallenges } from "./challengeStore";
import type { Sample, Work } from "./data";
import { achieved, type Challenge, units } from "./insights";
import { localDay, midnight, type Summary } from "./statistics";

const props = defineProps<{
  summary: Summary;
  longest: number;
  records: Sample[];
  books: Work[];
  now: Date;
}>();
const { t, locale } = useI18n();

const badges = ref(false);
const challenges = ref<Challenge[]>([]);
const error = ref(false);
const name = ref("");
const unit = ref<Challenge["unit"]>("days");
const target = ref(7);
const from = ref(localDay(props.now));
const to = ref(localDay(midnight(props.now, 29)));
const form = ref<HTMLDetailsElement>();
try {
  const saved = loadChallenges(localStorage);
  challenges.value = saved.challenges;
  badges.value = saved.badges;
} catch {
  error.value = true;
}
function save(items: Challenge[], show: boolean) {
  try {
    storeChallenges(localStorage, items, show);
    challenges.value = items;
    badges.value = show;
    error.value = false;
    return true;
  } catch {
    error.value = true;
    return false;
  }
}
function toggle(event: Event) {
  const input = event.target as HTMLInputElement;
  if (!save(challenges.value, input.checked)) input.checked = badges.value;
}
function create() {
  if (!name.value.trim() || from.value > to.value) return;
  if (
    save(
      [
        ...challenges.value,
        {
          name: name.value.trim(),
          unit: unit.value,
          target: target.value,
          from: from.value,
          to: to.value,
        },
      ],
      badges.value,
    )
  ) {
    name.value = "";
    if (form.value) form.value.open = false;
  }
}
const progress = computed(() =>
  challenges.value.map((c) => ({
    ...c,
    value: achieved(c, props.summary.days, props.books, props.records, props.now),
  })),
);
const milestones = computed(() => [
  { key: "first", value: props.summary.completed, target: 1 },
  { key: "week", value: props.longest, target: 7 },
  { key: "hours", value: Math.floor(props.summary.total / 3600000), target: 100 },
  { key: "hundred", value: props.summary.activeDays, target: 100 },
]);
const date = (key: string) => new Date(`${key}T12:00:00`).toLocaleDateString(locale.value);
</script>
<template>
  <section class="panel goals">
    <div class="line">
      <h2><Trophy aria-hidden="true" />{{ t("insights.milestones") }}</h2>
      <label class="line"
        ><input type="checkbox" :checked="badges" @change="toggle">{{ t("insights.badges") }}</label
      >
    </div>
    <div class="tiles">
      <div
        v-for="m in milestones"
        :key="m.key"
        class="tile"
        :class="{ earned: m.value >= m.target }"
      >
        <Award v-if="badges && m.value >= m.target" :aria-label="t('insights.earned')" />
        <b>{{ t(`insights.${m.key}`) }}</b>
        <span>{{ m.value.toLocaleString(locale) }} / {{ m.target }}</span>
      </div>
    </div>
    <h2>{{ t("insights.challenges") }}</h2>
    <small>{{ t("insights.private") }}</small>
    <div v-for="(c, i) in progress" :key="i" class="challenge">
      <div class="line">
        <b><Award v-if="badges && c.value >= c.target" aria-hidden="true" />{{ c.name }}</b>
        <button
          type="button"
          class="chip"
          :aria-label="t('insights.remove', { name: c.name })"
          @click="
            save(
              challenges.filter((_, j) => i !== j),
              badges,
            )
          "
        >
          <Trash2 />
        </button>
      </div>
      <progress
        :value="Math.min(c.target, c.value)"
        :max="c.target"
        :aria-label="c.name"
      ></progress>
      <div class="line">
        <small>{{ date(c.from) }} – {{ date(c.to) }}</small>
        <strong
          >{{ c.value }} / {{ c.target }} {{ t(`insights.${c.unit}`) }}
          {{
            c.value >= c.target
              ? t("insights.earned")
              : c.to < localDay(now)
                ? t("insights.expired")
                : ""
          }}</strong
        >
      </div>
    </div>
    <details ref="form">
      <summary>{{ t("insights.new") }}</summary>
      <form class="tiles" @submit.prevent="create">
        <label>{{ t("insights.name") }}<input v-model="name" maxlength="80" required></label>
        <label
          >{{ t("insights.metric")
          }}<select v-model="unit">
            <option v-for="u in units" :key="u" :value="u">{{ t(`insights.${u}`) }}</option>
          </select></label
        >
        <label
          >{{ t("insights.target")
          }}<input type="number" v-model.number="target" min="1" max="1000000" required></label
        >
        <label
          >{{ t("insights.from")
          }}<input type="date" v-model="from" min="1000-01-01" max="9999-12-31" required></label
        >
        <label
          >{{ t("insights.to")
          }}<input type="date" v-model="to" :min="from" max="9999-12-31" required></label
        >
        <button class="action" type="submit" :disabled="!name.trim()">
          <Plus />{{ t("insights.add") }}
        </button>
      </form>
    </details>
    <p v-if="error" role="alert">{{ t("insights.storage") }}</p>
  </section>
</template>
<style scoped>
.goals,
.challenge,
.tile,
form label {
  display: grid;
  min-width: 0;
  gap: 0.55rem;
  overflow-wrap: anywhere;
  grid-template-columns: minmax(0, 1fr);
}
.goals {
  gap: 1rem;
}
.line,
h2 {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  flex-wrap: wrap;
  margin: 0;
}
.line {
  justify-content: space-between;
}
input[type="checkbox"] {
  width: 1.2rem;
  height: 1.2rem;
}
.tiles {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
  gap: 0.8rem;
}
.tile {
  border: 1px solid var(--line);
  border-radius: var(--radius);
  padding: 0.8rem;
}
.earned {
  background: var(--selected);
}
svg,
strong,
summary,
.earned {
  color: var(--primary);
}
small {
  color: var(--secondary);
}
summary {
  cursor: pointer;
  font-weight: 650;
  padding: 0.6rem 0;
}
progress {
  width: 100%;
  accent-color: var(--primary);
}
form {
  align-items: end;
  padding: 0.7rem 0;
}
form input,
select {
  min-width: 0;
  width: 100%;
  font: inherit;
  background: var(--surface);
  color: var(--ink);
  border: 1px solid var(--line);
  padding: 0.5rem;
  border-radius: var(--radius);
  min-height: var(--tap);
}
</style>
