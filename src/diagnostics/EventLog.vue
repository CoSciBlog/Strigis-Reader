<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import { useLabels } from "../tools/service";
import {
  command,
  configure,
  type Entry,
  filterEntries,
  levels,
  logRevision,
  policy,
  systems,
} from "./monitor";

const props = defineProps<{ entries: Entry[]; support: boolean }>();
const emit = defineEmits<{ clear: [] }>();
const ids = defineModel<number[]>({ required: true });
const { t, locale, failure } = useLabels();
const level = ref(""),
  system = ref(""),
  query = ref(""),
  page = ref(0),
  limit = 40;
const visible = computed(() =>
  filterEntries(props.entries, level.value, system.value, query.value),
);
const rows = computed(() => visible.value.slice(page.value * limit, (page.value + 1) * limit));
const chosen = computed(() => props.entries.filter((e) => ids.value.includes(e.id)));
const busy = ref(false),
  notice = ref(""),
  error = ref(""),
  confirm = ref<"prune" | "delete">();
const settings = ref({ ...policy.value });
const configuration = ref(false),
  recent = ref(false),
  preview = ref<{ ticket: string; text: string }>();
const format = computed(
  () => new Intl.DateTimeFormat(locale.value, { dateStyle: "short", timeStyle: "medium" }),
);
function discard() {
  if (preview.value)
    void command("discard").catch((e) => {
      error.value = failure(e);
    });
  preview.value = undefined;
}
watch([level, system, query], () => {
  page.value = 0;
});
watch(
  () => props.support,
  () => {
    discard();
    notice.value = error.value = "";
    confirm.value = undefined;
  },
);
watch([configuration, recent, () => ids.value.join(",")], discard);
onUnmounted(discard);
let alive = true;
onUnmounted(() => {
  alive = false;
});
async function run(
  action: "settings" | "delete" | "copy" | "logs" | "preview" | "save",
  text = false,
) {
  if (busy.value) return;
  busy.value = true;
  error.value = notice.value = "";
  try {
    if (action === "settings") {
      if (settings.value.keep < props.entries.length && confirm.value !== "prune") {
        confirm.value = "prune";
        return;
      }
      await configure({
        ...policy.value,
        keep: settings.value.keep,
        level: settings.value.level,
        enabled: true,
      });
      confirm.value = undefined;
      notice.value = t("tools.saved");
    }
    if (action === "delete") {
      if (confirm.value !== "delete") {
        confirm.value = "delete";
        return;
      }
      await command("clear", { confirmed: true });
      logRevision.value++;
      confirm.value = undefined;
      ids.value = [];
      page.value = 0;
      emit("clear");
      notice.value = t("tools.cleared");
    }
    if (action === "copy") {
      await navigator.clipboard.writeText(JSON.stringify(chosen.value, null, 2));
      notice.value = t("dev.copied");
    }
    if (action === "preview") {
      const selected = [...ids.value];
      const data = await command<{ ticket: string; text: string }>("preview", {
        selection: { ids: selected, configuration: configuration.value, recent: recent.value },
      });
      if (!alive || !props.support || selected.join(",") !== ids.value.join(",")) {
        await command("discard");
        return;
      }
      preview.value = data;
    }
    if (action === "logs" || action === "save") {
      const saved = await command<boolean>(
        action,
        action === "logs" ? { ids: [...ids.value], text } : { ticket: preview.value?.ticket },
      );
      notice.value = t(saved ? "dev.saved" : "tools.errors.cancelled");
      if (saved) preview.value = undefined;
    }
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
  }
}
</script>
<template>
  <section class="panel">
    <h3>{{ t(support ? "dev.support" : "dev.logs") }}</h3>
    <template v-if="support">
      <p>{{ t("dev.exportHint") }}</p>
      <p>{{ t("dev.selected", { n: ids.length }) }}</p>
      <label class="check"
        ><input type="checkbox" v-model="configuration" :disabled="busy">{{
          t("dev.configuration")
        }}</label
      >
      <label class="check"
        ><input type="checkbox" v-model="recent" :disabled="busy">{{ t("dev.recent") }}</label
      >
      <div class="rowbar">
        <button
          v-if="!preview"
          class="action"
          type="button"
          :disabled="busy"
          @click="run('preview')"
        >
          {{ t("dev.preview") }}
        </button>
        <template v-else>
          <button class="action" type="button" :disabled="busy" @click="run('save')">
            {{ t("dev.saveZip") }}
          </button>
          <button class="quiet" type="button" :disabled="busy" @click="discard">
            {{ t("cancel") }}
          </button>
        </template>
      </div>
      <template v-if="preview">
        <h4>{{ t("dev.included") }}</h4>
        <textarea
          readonly
          rows="15"
          :aria-label="t('dev.included')"
          :value="preview.text"
        ></textarea>
      </template>
    </template>
    <template v-else>
      <details>
        <summary>{{ t("dev.retention") }}</summary>
        <form class="stack" @submit.prevent="run('settings')">
          <div class="fields">
            <label
              >{{ t("dev.minimum")
              }}<select v-model="settings.level">
                <option v-for="l in levels" :key="l" :value="l">{{ t(`dev.levels.${l}`) }}</option>
              </select></label
            >
            <label
              >{{ t("dev.keep")
              }}<input
                type="number"
                v-model.number="settings.keep"
                min="100"
                max="5000"
                required
                @input="confirm = undefined"
              ></label
            >
          </div>
          <p>{{ t("dev.rotate") }}</p>
          <p v-if="confirm === 'prune'" class="warning">{{ t("dev.prune") }}</p>
          <div class="rowbar">
            <button class="quiet" type="submit" :disabled="busy">
              {{ t(confirm === "prune" ? "cloud.forget" : "tools.save") }}
            </button>
            <button class="quiet" type="button" :disabled="busy" @click="run('delete')">
              {{ t(confirm === "delete" ? "cloud.forget" : "dev.delete") }}
            </button>
            <button v-if="confirm" type="button" class="quiet" @click="confirm = undefined">
              {{ t("cancel") }}
            </button>
          </div>
          <p v-if="confirm === 'delete'" class="warning">{{ t("dev.removeHint") }}</p>
        </form>
      </details>
      <div class="fields">
        <label>{{ t("dev.filter") }}<input type="search" v-model="query"></label>
        <label
          >{{ t("logLevel")
          }}<select v-model="level">
            <option value="">{{ t("dev.all") }}</option>
            <option v-for="l in levels" :key="l" :value="l">{{ t(`dev.levels.${l}`) }}</option>
          </select></label
        >
        <label
          >{{ t("dev.subsystem")
          }}<select v-model="system">
            <option value="">{{ t("dev.all") }}</option>
            <option v-for="s in systems" :key="s" :value="s">{{ t(`dev.${s}`) }}</option>
          </select></label
        >
      </div>
      <p>
        {{ t("dev.selected", { n: ids.length }) }} · {{ t("dev.matches", { n: visible.length }) }}
      </p>
      <div class="rowbar">
        <button
          class="quiet"
          type="button"
          :disabled="!visible.length || busy"
          @click="ids = visible.map((e) => e.id)"
        >
          {{ t("dev.selectMatches") }}
        </button>
        <button
          class="quiet"
          type="button"
          :disabled="!ids.length || busy"
          @click="run('logs', true)"
        >
          {{ t("dev.exportLog") }}
        </button>
        <button class="quiet" type="button" :disabled="!ids.length || busy" @click="run('copy')">
          {{ t("dev.copy") }}
        </button>
        <button class="quiet" type="button" :disabled="!ids.length || busy" @click="run('logs')">
          {{ t("dev.export") }}
        </button>
        <button v-if="ids.length" class="quiet" type="button" @click="ids = []">
          {{ t("dev.deselect") }}
        </button>
      </div>
    </template>
    <p v-if="busy || notice" role="status">{{ busy ? t("read.loading") : notice }}</p>
    <p v-if="error" role="alert" class="warning">{{ error }}</p>
    <div v-if="!support">
      <label class="check event" v-for="e in rows" :key="e.id">
        <input type="checkbox" :value="e.id" v-model="ids">
        <span
          ><small
            >{{ format.format(e.at) }} · {{ t(`dev.levels.${e.level}`) }} ·
            {{ t(`dev.${e.subsystem}`) }}</small
          >
          <code>{{ e.event }}</code>
        </span>
      </label>
      <div v-if="page || visible.length > limit" class="rowbar">
        <button class="quiet" type="button" :disabled="page === 0" @click="page--">
          {{ t("dev.prev") }}
        </button>
        <button
          class="quiet"
          type="button"
          :disabled="(page + 1) * limit >= visible.length"
          @click="page++"
        >
          {{ t("dev.next") }}
        </button>
      </div>
    </div>
  </section>
</template>
