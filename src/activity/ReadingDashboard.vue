<script setup lang="ts">
import {
  BookOpen,
  ChevronLeft,
  ChevronRight,
  Download,
  Flame,
  Target,
  Timer,
  Trash2,
} from "@lucide/vue";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useNotifications } from "../notifications";
import { activity, diagnostic, type Snapshot } from "./data";
import { type Dataset, type Extension, serialize } from "./export";
import { duration as formatDuration } from "./format";
import { longestRun } from "./insights";
import Challenges from "./ReadingChallenges.vue";
import ReadingInsights from "./ReadingInsights.vue";
import { localDay, midnight, summarize, uniqueSessions } from "./statistics";
import YearReview from "./YearReview.vue";

const props = defineProps<{ history: boolean }>();
const emit = defineEmits<{ cleared: [] }>();
const { t, locale } = useI18n();
const native = isTauri();
const data = shallowRef<Snapshot>();
const library = ref("");
const book = ref("");
const notices = useNotifications();
const error = ref(false);
const busy = ref(false);
const confirm = ref(false);
const now = ref(new Date());
const month = ref(new Date(now.value.getFullYear(), now.value.getMonth(), 1));
const goal = ref(0);
const limit = ref(30);
const selection = ref<Dataset>(props.history ? "history" : "statistics");
const format = ref<Extension>("json");
const notice = ref("");
const calendarDay = ref("");
const timer = window.setInterval(() => {
  now.value = new Date();
}, 60_000);
onUnmounted(() => clearInterval(timer));
async function load() {
  data.value = await activity("snapshot", {});
  goal.value = data.value.goal;
  diagnostic("summary");
}
async function run(action: () => Promise<void>) {
  error.value = false;
  busy.value = true;
  notice.value = "";
  try {
    await action();
  } catch {
    error.value = true;
    notices.post({ key: "journal.error", error: true });
  } finally {
    busy.value = false;
  }
}
onMounted(() => {
  if (native) void run(load);
});
async function clear() {
  await activity("clear", {});
  emit("cleared");
  book.value = library.value = "";
  confirm.value = false;
  await load();
  notice.value = "cleared";
}
async function saveGoal() {
  await activity("goal", { minutes: goal.value });
  if (data.value) data.value = { ...data.value, goal: goal.value };
  notice.value = "saved";
}
const libraries = computed(() => {
  const result = new Map(data.value?.books.map((b) => [b.library, b.name]));
  if (!props.history)
    for (const item of data.value?.inventory ?? [])
      if (item.name) result.set(item.library, item.name);
  return result;
});
const available = computed(() =>
  (data.value?.books ?? [])
    .filter((b) => !library.value || library.value === b.library)
    .sort((a, b) => a.title.localeCompare(b.title, locale.value)),
);
const books = computed(() => available.value.filter((b) => !book.value || book.value === b.id));
const byId = computed(() => new Map(books.value.map((b) => [b.id, b])));
function records(category: "history" | "statistics") {
  const extra = data.value?.projections?.filter((s) => s.projection === category) ?? [];
  return uniqueSessions(
    [...(data.value?.sessions ?? []), ...extra].filter((s) => byId.value.has(s.book)),
  ).reverse();
}
const sessions = computed(() => records("history"));
const measurements = computed(() => records("statistics"));
const summary = computed(() => summarize(measurements.value, books.value, now.value));
const longest = computed(() => longestRun(summary.value.days));
const unread = computed(() =>
  (data.value?.inventory ?? []).reduce(
    (n, item) => n + (!library.value || item.library === library.value ? (item.unread ?? 0) : 0),
    0,
  ),
);
const inventory = computed(() =>
  data.value?.inventory?.reduce(
    (sum, item) => (!library.value || item.library === library.value ? sum + item.count : sum),
    0,
  ),
);
function showMonth(date: Date) {
  month.value = date;
  calendarDay.value = "";
}
const dates = computed(() => {
  const year = month.value.getFullYear(),
    m = month.value.getMonth();
  return Array.from({ length: new Date(year, m + 1, 0).getDate() }, (_, i) => {
    const date = new Date(year, m, i + 1);
    const key = localDay(date);
    const time = summary.value.days[key] ?? 0;
    return {
      key,
      time,
      label: `${date.toLocaleDateString(locale.value, { dateStyle: "medium" })} · ${duration(time)}`,
    };
  });
});
const maxTime = computed(() => Math.max(...dates.value.map((d) => d.time), 1));
const recent = computed(() =>
  Array.from({ length: 7 }, (_, i) => {
    const date = midnight(now.value, i - 6);
    const key = localDay(date);
    const time = summary.value.days[key] ?? 0;
    return {
      key,
      time,
      day: date.toLocaleDateString(locale.value, { weekday: "short" }),
      label: `${date.toLocaleDateString(locale.value)} · ${duration(time)}`,
    };
  }),
);
const peak = computed(() => Math.max(...recent.value.map((d) => d.time)));
const weekdays = computed(() =>
  Array.from({ length: 7 }, (_, i) =>
    new Date(2024, 0, i + 1).toLocaleDateString(locale.value, { weekday: "short" }),
  ),
);
function shift(delta: number) {
  month.value = new Date(month.value.getFullYear(), month.value.getMonth() + delta, 1);
  calendarDay.value = "";
}
watch([book, library], () => {
  calendarDay.value = "";
  confirm.value = false;
  limit.value = 30;
  notice.value = "";
});
watch(selection, () => {
  if (format.value === "md" && selection.value !== "marks") format.value = "json";
  notice.value = "";
});
function number(n: number) {
  return n.toLocaleString(locale.value);
}
function duration(ms: number) {
  return formatDuration(ms, locale.value);
}
const times = ["today", "week", "month", "year"] as const;
const counts = ["started", "completed", "current", "sessions", "activeDays"] as const;
const rates = ["wpm", "secondsPerPage", "pagesPerHour"] as const;
async function saveFile() {
  const marks =
    selection.value === "marks"
      ? (await activity("marks", { book: book.value || undefined })).filter((m) =>
          byId.value.has(m.book),
        )
      : [];
  if (
    (selection.value === "marks" && !marks.length) ||
    (selection.value === "history" && !sessions.value.length)
  ) {
    notice.value = "none";
    return;
  }
  const content = serialize(
    selection.value,
    format.value,
    books.value,
    sessions.value,
    marks,
    summary.value,
    data.value?.goal ?? 0,
  );
  const saved = await invoke<boolean>("export_reading", { extension: format.value, content });
  notice.value = saved ? "exported" : "cancelled";
}
</script>
<template>
  <div class="journal">
    <p class="panel" v-if="!native">{{ t("journal.preview") }}</p>

    <template v-if="data">
      <div class="journal-line filters">
        <label
          >{{ t("journal.library") }}
          <select v-model="library" @change="book = ''">
            <option value="">{{ t("journal.all") }}</option>
            <option v-for="[ id, name ] in libraries" :value="id" :key="id">{{ name }}</option>
          </select>
        </label>
        <label
          >{{ t("journal.book")
          }}<select v-model="book">
            <option value="">{{ t("journal.all") }}</option>
            <option v-for="b in available" :key="b.id" :value="b.id">{{ b.title }}</option>
          </select></label
        >
      </div>
      <template v-if="history">
        <p v-if="!sessions.length" class="panel">{{ t("journal.noHistory") }}</p>
        <ol v-else class="log-list">
          <li v-for="s in sessions.slice(0, limit)" :key="s.id">
            <BookOpen aria-hidden="true" />
            <div>
              <a :href="`#libraries/${byId.get(s.book)?.library}/${s.book}/read`">{{
                byId.get(s.book)?.title
              }}</a>
              <p>
                {{
                  new Date(s.started).toLocaleString(locale, {
                    dateStyle: "medium",
                    timeStyle: "short",
                  })
                }} ·
                {{
                  t(
                    s.mode === "listen"
                      ? "speech"
                      : s.mode === "rapid"
                        ? "studio.rapid"
                        : `read.${s.mode}`,
                  )
                }}
              </p>
              <small v-if="s.state === 'interrupted'">{{ t("journal.cutShort") }}</small>
            </div>
            <strong>{{ duration(s.active) }}</strong>
          </li>
        </ol>
        <button type="button" class="chip" v-if="limit < sessions.length" @click="limit += 30">
          {{ t("journal.more") }}
        </button>
      </template>
      <template v-else>
        <section class="summary-band">
          <div>
            <h2><Timer />{{ t("journal.total") }}</h2>
            <strong>{{ duration(summary.total) }}</strong>
          </div>
          <div>
            <h2><Flame />{{ t("journal.streak") }}</h2>
            <strong>{{ t("journal.days", { n: number(summary.streak) }, summary.streak) }}</strong>
          </div>
          <div>
            <h2><Flame />{{ t("insights.longest") }}</h2>
            <strong>{{ t("journal.days", { n: number(longest) }, longest) }}</strong>
          </div>
        </section>
        <dl class="time-row">
          <div v-for="key in times" :key="key">
            <dt>{{ t(`journal.${key}`) }}</dt>
            <dd>{{ duration(summary[key]) }}</dd>
          </div>
        </dl>
        <section class="panel">
          <YearReview
            :key="JSON.stringify([library, book])"
            :records="measurements"
            :books="books"
            :single="!!book"
            :library-name="library ? libraries.get(library) : undefined"
            :summary="summary"
            :now="now"
            @month="showMonth"
          />
        </section>
        <ReadingInsights
          :records="measurements"
          :books="books"
          :now="now"
          :unread="unread"
          :single="!!book"
          :device="data.device"
          :all="data.sessions"
        />
        <Challenges
          v-if="!book && !library"
          :records="measurements"
          :books="books"
          :now="now"
          :summary="summary"
          :longest="longest"
        />
        <div class="journal-columns">
          <section class="panel calendar">
            <h2>{{ t("journal.calendar") }}</h2>
            <div class="journal-line">
              <button type="button" :aria-label="t('journal.prev')" @click="shift(-1)">
                <ChevronLeft />
              </button>
              <strong>{{
                month.toLocaleDateString(locale, { month: "long", year: "numeric" })
              }}</strong>
              <button type="button" :aria-label="t('journal.next')" @click="shift(1)">
                <ChevronRight />
              </button>
            </div>
            <div class="calendar-grid">
              <span v-for="day in weekdays" :key="day">{{ day }}</span>
              <button
                v-for="(d, i) in dates"
                :key="d.key"
                type="button"
                :style="{ gridColumnStart: i === 0 ? ((month.getDay() + 6) % 7) + 1 : undefined }"
                :aria-label="d.label"
                :title="d.label"
                :class="{ today: d.key === localDay(now), chosen: calendarDay === d.label }"
                @click="calendarDay = d.label"
              >
                {{ number(i + 1)
                }}<i
                  v-if="d.time"
                  :style="{ width: `${Math.max(12, (d.time / maxTime) * 90)}%` }"
                ></i>
              </button>
            </div>
            <p aria-live="polite">{{ calendarDay || t("journal.choose") }}</p>
            <template v-if="peak">
              <h3>{{ t("journal.seven") }}</h3>
              <div class="calendar-grid trend">
                <button
                  v-for="d in recent"
                  :key="d.key"
                  type="button"
                  :title="d.label"
                  :aria-label="d.label"
                  @click="calendarDay = d.label"
                >
                  <span
                    :style="{ height: `${d.time ? Math.max(4, (d.time / peak) * 80) : 0}px` }"
                  ></span>{{ d.day }}
                </button>
              </div>
            </template>
          </section>
          <div class="journal">
            <section class="panel">
              <h2>{{ t("journal.lifetime") }}</h2>
              <dl class="pairs">
                <template v-if="!book && inventory != null">
                  <dt>{{ t("journal.inventory") }}</dt>
                  <dd>{{ number(inventory) }}</dd>
                </template>
                <template v-for="key in counts" :key="key"
                  ><dt>{{ t(`journal.${key}`) }}</dt>
                  <dd>{{ number(summary[key]) }}</dd></template
                >
                <dt>{{ t("journal.dailyAverage") }}</dt>
                <dd>{{ duration(summary.dailyAverage) }}</dd>
                <dt>{{ t("journal.average") }}</dt>
                <dd>{{ duration(summary.average) }}</dd>
              </dl>
              <h3>{{ t("journal.estimates") }}</h3>
              <dl class="pairs">
                <dt>{{ t("journal.words") }}</dt>
                <dd>{{ number(summary.words) }}</dd>
                <dt>{{ t("journal.pages") }}</dt>
                <dd>{{ number(summary.pages) }}</dd>
                <template v-for="key in rates" :key="key">
                  <dt>{{ t(`journal.${key}`) }}</dt>
                  <dd>
                    {{
                      summary[key]?.toLocaleString(locale, { maximumFractionDigits: 1 }) ??
                      t("unavailable")
                    }}
                  </dd>
                </template>
              </dl>
            </section>
            <section class="panel" v-if="!book && !library">
              <h2><Target />{{ t("journal.goal") }}</h2>
              <progress
                v-if="data.goal"
                :aria-label="t('journal.goal')"
                :value="Math.min(summary.today, data.goal * 60000)"
                :max="data.goal * 60000"
              ></progress>
              <p v-if="data.goal">
                {{ duration(summary.today) }} / {{ duration(data.goal * 60000) }}
              </p>
              <form class="journal-line" @submit.prevent="run(saveGoal)">
                <label
                  >{{ t("journal.minutes")
                  }}<input type="number" v-model.number="goal" min="0" max="1440" required></label
                >
                <button class="chip" :disabled="busy" type="submit">{{ t("journal.save") }}</button>
              </form>
            </section>
          </div>
        </div>
      </template>
      <section class="panel">
        <h2><Download />{{ t("journal.export") }}</h2>
        <p>{{ t("journal.private") }}</p>
        <div class="journal-line">
          <label
            >{{ t("journal.dataset")
            }}<select v-model="selection">
              <option value="statistics">{{ t("statistics") }}</option>
              <option value="history">{{ t("history") }}</option>
              <option value="marks">{{ t("read.marks") }}</option>
            </select></label
          >
          <label
            >{{ t("journal.format")
            }}<select v-model="format">
              <option value="json">{{ t("journal.json") }}</option>
              <option value="csv">{{ t("journal.csv") }}</option>
              <option value="md" v-if="selection === 'marks'">{{ t("journal.md") }}</option>
            </select></label
          >
          <button type="button" class="action" :disabled="busy" @click="run(saveFile)">
            {{ t("journal.export") }}
          </button>
        </div>
        <p role="status" v-if="notice">{{ t(`journal.${notice}`) }}</p>
        <p v-if="error" role="alert">{{ t("journal.error") }}</p>
      </section>
      <div class="journal-line" v-if="!book && !library">
        <button type="button" class="chip" v-if="!confirm" @click="confirm = true">
          <Trash2 />{{ t("journal.clear") }}
        </button>
        <template v-else>
          <p>{{ t("journal.warning") }}</p>
          <button type="button" class="chip" @click="confirm = false">{{ t("cancel") }}</button>
          <button type="button" class="action" :disabled="busy" @click="run(clear)">
            {{ t("journal.confirm") }}
          </button>
        </template>
      </div>
    </template>
  </div>
</template>
<style scoped>
.journal,
.journal .panel,
.journal label {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: var(--gap);
  align-content: start;
  min-width: 0;
  overflow-wrap: anywhere;
}
.journal .panel {
  padding: clamp(0.85rem, 2vw, 1.5rem);
}
.journal h2,
.journal-line {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  flex-wrap: wrap;
}
.log-list svg,
.journal h2 svg {
  color: var(--primary);
}
.journal-line {
  align-items: end;
}
.journal label {
  font-weight: 600;
  gap: 0.3rem;
  flex: 1 1 9rem;
}
.journal select,
.journal input {
  width: 100%;
  min-width: 0;
  min-height: var(--tap);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--surface);
  color: var(--ink);
  padding: 0.5rem;
  font: inherit;
}
.summary-band,
.time-row,
.journal-columns {
  display: grid;
  gap: var(--gap);
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
}
.summary-band {
  background: var(--surface);
  border: 1px solid var(--line);
  box-shadow: var(--lift);
  padding: clamp(1rem, 3vw, 2rem);
  border-radius: var(--large);
}
.summary-band strong {
  color: var(--primary);
  display: block;
  font-size: clamp(1.6rem, 3vw, 2.4rem);
  font-variant-numeric: tabular-nums;
  letter-spacing: -0.03em;
}
.time-row {
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 8.6rem), 1fr));
  padding: 0.7rem 0;
}
.time-row div {
  border-inline-start: 3px solid var(--line);
  padding-inline-start: 1rem;
}
.journal dt,
.journal p {
  color: var(--secondary);
}
.journal dd {
  margin: 0;
  font-weight: 650;
}
.time-row dd {
  font-size: 1.2rem;
}
.pairs {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 0.4rem 1rem;
}
.pairs dd {
  text-align: end;
}
.calendar .journal-line {
  align-items: center;
  justify-content: space-between;
}
.calendar-grid {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0.25rem;
  text-align: center;
}
.calendar-grid span {
  font-size: 0.85em;
  color: var(--secondary);
}
.calendar button {
  border-radius: 0.7rem;
  position: relative;
  background: var(--surface);
  color: var(--ink);
  min-height: 2.65rem;
  min-width: 0;
  padding: 0;
  justify-content: center;
}
.calendar button.today {
  border: 2px solid var(--primary);
}
.trend button {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: end;
  gap: 0.25rem;
  font-size: 0.85em;
  padding-block: 0.45rem;
}
.trend button span {
  width: 52%;
  background: var(--primary);
  border-radius: 0.4rem;
}
.calendar button.chosen,
.calendar button:hover {
  background: var(--selected);
}
.calendar i {
  position: absolute;
  height: 4px;
  bottom: 0.22rem;
  left: 5%;
  border-radius: 3px;
  background: var(--primary);
}
.journal .chip {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  min-height: var(--tap);
  padding: 0.6rem 1rem;
  border-radius: var(--radius);
  background: var(--selected);
  color: var(--ink);
  font-weight: 600;
}
.calendar .journal-line button {
  width: var(--tap);
  min-height: var(--tap);
}
.journal progress {
  width: 100%;
  accent-color: var(--primary);
}
.log-list {
  padding: 0;
  list-style: none;
}
.log-list li {
  display: grid;
  align-items: center;
  grid-template-columns: auto minmax(0, 1fr) auto;
  gap: var(--gap);
  padding-block: var(--gap);
  border-bottom: 1px solid var(--line);
}
.log-list a {
  color: var(--primary);
  font-weight: 650;
  font-size: 1.1em;
}
</style>
