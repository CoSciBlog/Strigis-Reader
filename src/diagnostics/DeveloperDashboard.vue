<script setup lang="ts">
import {
  Activity,
  BookOpen,
  Cloud,
  Database as DatabaseIcon,
  FileArchive,
  Logs,
  Monitor,
  ShieldCheck,
} from "@lucide/vue";
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useLabels } from "../tools/service";
import EventLog from "./EventLog.vue";
import {
  command,
  type Database,
  type Entry,
  lastReader,
  mergeEntries,
  policy,
  problem,
  type Sample,
  type System,
} from "./monitor";
import SyncReport from "./SyncReport.vue";
import "./diagnostics.css";

const props = defineProps<{ basic: Record<string, string> }>();
const { t, bytes, date, locale, failure } = useLabels();
const sections = {
  application: Monitor,
  performance: Activity,
  logs: Logs,
  reader: BookOpen,
  database: DatabaseIcon,
  synchronization: Cloud,
  support: FileArchive,
};
const tab = ref<keyof typeof sections>("application");
const system = ref<System>(),
  sample = shallowRef<Sample>(),
  logs = shallowRef<Entry[]>([]);
const database = ref<Database>(),
  error = ref(""),
  busy = ref(false),
  confirm = ref(false),
  done = ref(false);
const stats = computed(() => sample.value?.metrics);
const selected = ref<number[]>([]);
const tick = ref<number>();
const count = (n: number) => n.toLocaleString(locale.value, { maximumFractionDigits: 2 });
const time = (n?: number) =>
  n === undefined
    ? t("unavailable")
    : new Intl.NumberFormat(locale.value, {
        style: "unit",
        unit: "millisecond",
        maximumFractionDigits: 2,
      }).format(n);
const measurements = ["startup", "parse", "scan", "sync", "query", "background"] as const;
const systemRows = computed(() => {
  const s = system.value;
  return {
    ...Object.fromEntries(Object.entries(props.basic).map(([k, v]) => [t(k), v])),
    ...(s && {
      [t("dev.built")]: date(s.built * 1000),
      [t("dev.type")]: t(s.debug ? "dev.debug" : "dev.release"),
      [t("dev.os")]: s.osVersion ?? t("unavailable"),
      [t("dev.webview")]: s.webview ?? t("unavailable"),
    }),
  };
});
let handle = 0,
  frame = 0,
  closed = false,
  running = false,
  epoch = 0;
function reset() {
  epoch++;
  logs.value = [];
  selected.value = [];
  sample.value = undefined;
  error.value = "";
}
async function refresh() {
  if (document.hidden || closed || running) return;
  running = true;
  const generation = epoch;
  try {
    const result = await command<Sample>("sample", { after: logs.value[0]?.id ?? 0 });
    if (generation !== epoch || closed) return;
    sample.value = result;
    if (result.entries.length || logs.value.length > policy.value.keep) {
      logs.value = mergeEntries(logs.value, result.entries, policy.value.keep);
      const current = new Set(logs.value.map((e) => e.id));
      selected.value = selected.value.filter((id) => current.has(id));
    }
  } catch (e) {
    error.value = failure(e);
  } finally {
    running = false;
  }
}
onMounted(async () => {
  handle = window.setInterval(refresh, 1250);
  void refresh();
  try {
    system.value = await command<System>("system");
  } catch (e) {
    error.value = failure(e);
  }
});
onUnmounted(() => {
  closed = true;
  clearInterval(handle);
  cancelAnimationFrame(frame);
});
function sampleFrames() {
  cancelAnimationFrame(frame);
  tick.value = undefined;
  let first = 0,
    frames = 0;
  function step(at: number) {
    if (document.hidden || closed || tab.value !== "performance") return;
    if (!first) first = at;
    if (frames === 60) {
      tick.value = (at - first) / frames;
      return;
    }
    frames++;
    frame = requestAnimationFrame(step);
  }
  frame = requestAnimationFrame(step);
}
watch(tab, (key) => {
  confirm.value = false;
  done.value = false;
  if (key === "performance") sampleFrames();
});
async function check(optimize = false) {
  if (busy.value) return;
  busy.value = true;
  error.value = "";
  done.value = false;
  try {
    if (optimize && confirm.value) {
      await command("optimize", { confirmed: true });
      done.value = true;
    }
    database.value = await command<Database>("check");
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
    confirm.value = false;
  }
}
const readerErrors = computed(() =>
  logs.value
    .filter((v) => v.subsystem === "reader" && ["warn", "error"].includes(v.level))
    .slice(0, 5),
);
</script>
<template>
  <div class="tools diagnostics">
    <header class="heading">
      <ShieldCheck aria-hidden="true" />
      <div>
        <h3>{{ t("dev.dashboard") }}</h3>
        <p>{{ t("dev.local") }}</p>
      </div>
      <a class="quiet" href="#settings/advanced">{{ t("advanced") }}</a>
    </header>
    <label class="section-select"
      >{{ t("diagnostics") }}
      <select v-model="tab">
        <option v-for="(_, key) in sections" :key="key" :value="key">{{ t(`dev.${key}`) }}</option>
      </select>
    </label>
    <fieldset class="tabs" :aria-label="t('diagnostics')">
      <button
        v-for="(icon, key) in sections"
        :key="key"
        type="button"
        :aria-pressed="tab === key"
        @click="tab = key"
      >
        <component :is="icon" aria-hidden="true" />{{ t(`dev.${key}`) }}
      </button>
    </fieldset>
    <p v-if="error || problem || sample?.failed" class="warning" role="alert">
      {{ error || t("diagnosticsError") }}
    </p>
    <section v-if="tab === 'application'" class="panel">
      <h3>{{ t("dev.application") }}</h3>
      <dl class="facts">
        <div v-for="(v, k) in systemRows" :key="k">
          <dt>{{ k }}</dt>
          <dd>{{ v }}</dd>
        </div>
      </dl>
      <template v-if="system"
        ><h4>{{ t("dev.flags") }}</h4>
        <p>{{ system.features.map((f) => t(`dev.cap.${f}`)).join(" · ") }}</p>
        <h4>{{ t("read.stats.capabilities") }}</h4>
        <p>{{ system.capabilities.map((f) => t(`dev.cap.${f}`)).join(" · ") }}</p></template
      >
    </section>
    <section class="panel" v-if="tab === 'performance'">
      <h3>{{ t("dev.performance") }}</h3>
      <p>{{ t("dev.timing") }}</p>
      <dl class="facts">
        <div v-for="name in measurements" :key="name">
          <dt>{{ t(`dev.${name}`) }}</dt>
          <dd>{{ time(stats?.last[name]) }}</dd>
        </div>
        <div>
          <dt>{{ t("read.stats.open") }}</dt>
          <dd>{{ lastReader ? count(lastReader.open) : t("unavailable") }}</dd>
        </div>
        <div>
          <dt>{{ t("read.stats.render") }}</dt>
          <dd>{{ lastReader ? count(lastReader.render) : t("unavailable") }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.frames") }}</dt>
          <dd>{{ time(tick) }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.memory") }}</dt>
          <dd>{{ stats?.memory ? bytes(stats.memory) : t("unavailable") }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.cache") }}</dt>
          <dd>{{ lastReader ? bytes(lastReader.bytes) : t("unavailable") }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.tasks") }}</dt>
          <dd>
            {{
              Object.entries(stats?.tasks ?? {})
                .map(([k, n]) => [t(`dev.${k}`), count(n)].join(" × "))
                .join(", ") || t("dev.idle")
            }}
          </dd>
        </div>
      </dl>
      <div class="rowbar">
        <button class="quiet" type="button" @click="sampleFrames">{{ t("dev.measure") }}</button>
        <a class="quiet" href="#settings/storage">{{ t("storage") }}</a>
      </div>
    </section>
    <section v-if="tab === 'reader'" class="panel">
      <h3>{{ t("dev.reader") }}</h3>
      <p>{{ t("dev.readerHint") }}</p>
      <dl v-if="lastReader" class="facts">
        <div v-for="(v, k) in lastReader" :key="k">
          <dt>{{ k === "bytes" ? t("dev.cache") : t(`read.stats.${k}`) }}</dt>
          <dd>
            {{
              Array.isArray(v)
                ? v.map((f) => t(`read.${f}`)).join(", ")
                : typeof v === "number"
                  ? k === "bytes"
                    ? bytes(v)
                    : count(v)
                  : v
            }}
          </dd>
        </div>
      </dl>
      <p v-else>{{ t("cloud.never") }}</p>
      <h4>{{ t("dev.recentErrors") }}</h4>
      <p v-for="e in readerErrors" :key="e.id">{{ date(e.at) }} · {{ e.event }}</p>
    </section>
    <section v-if="tab === 'database'" class="panel">
      <h3>{{ t("dev.database") }}</h3>
      <p>{{ t("dev.dbHelp") }}</p>
      <div class="rowbar">
        <button type="button" class="action" :disabled="busy" @click="check()">
          {{ t("dev.check") }}
        </button>
        <button
          class="quiet"
          v-if="!confirm"
          :disabled="busy"
          type="button"
          @click="confirm = true"
        >
          {{ t("dev.optimize") }}
        </button>
      </div>
      <div class="warning stack" v-if="confirm">
        <p>{{ t("dev.warning") }}</p>
        <div class="rowbar">
          <button class="quiet" type="button" :disabled="busy" @click="confirm = false">
            {{ t("cancel") }}
          </button>
          <button class="action" type="button" :disabled="busy" @click="check(true)">
            {{ t("dev.confirm") }}
          </button>
        </div>
      </div>
      <p v-if="busy" role="status">{{ t("read.loading") }}</p>
      <p v-if="done" role="status">{{ t("dev.optimized") }}</p>
      <template v-if="database">
        <p role="status">{{ t(database.ok ? "journal.ok" : "journal.bad") }}</p>
        <p>
          {{ t("dev.migrations") }} · {{ database.version }} / {{ database.target }} ·
          {{ database.size === undefined ? t("unavailable") : bytes(database.size) }}
        </p>
        <details>
          <summary>{{ t("dev.tables") }}</summary>
          <dl class="facts">
            <div v-for="(n, k) in database.tables" :key="k">
              <dt>{{ k }}</dt>
              <dd>{{ count(n) }}</dd>
            </div>
          </dl>
        </details>
      </template>
      <h4>{{ t("dev.slow") }}</h4>
      <p v-if="stats?.queries">
        {{ t("dev.queries") }} · {{ count(stats.queries) }} · {{ t("dev.peak") }}
        {{ time(stats.peak) }}
      </p>
      <p v-if="!stats?.slow.length">{{ t("cloud.never") }}</p>
      <p v-for="(q, i) in stats?.slow" :key="i">
        {{ date(q.at) }} · {{ t(`dev.kind.${q.kind}`) }} · {{ time(q.ms) }}
      </p>
    </section>
    <SyncReport v-if="tab === 'synchronization'" :network="sample?.network" />
    <EventLog
      v-if="tab === 'logs' || tab === 'support'"
      :support="tab === 'support'"
      :entries="logs"
      v-model="selected"
      @clear="reset"
    />
  </div>
</template>
