<script setup lang="ts">
import { Archive, Download, LockKeyhole, RotateCcw, ShieldCheck } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, onMounted, onUnmounted, ref } from "vue";
import { catalog, type Named } from "../catalog";
import { useNotifications } from "../notifications";
import { useCloud } from "../sync/cloud";
import BackupFolder from "./BackupFolder.vue";
import { service, useLabels } from "./service";

interface Copy {
  id: string;
  size: number;
  stamp: number;
  encrypted: number;
  safety: number;
}
interface Copies {
  rows: Copy[];
  accounts: Named[];
  retention: number;
}
interface Report {
  ticket: string;
  stamp: number;
  count: number;
  version: number;
  credentials: boolean;
  categories: string[];
  shelves: (Named & { count: number; missing: number; server?: string })[];
}
const groups = [
  "settings",
  "appearance",
  "profiles",
  "libraries",
  "metadata",
  "favorites",
  "progress",
  "bookmarks",
  "annotations",
  "sessions",
  "statistics",
  "sync",
];
const notices = useNotifications();
const { t, bytes, date, failureKey, locale } = useLabels(),
  cloud = useCloud(),
  native = isTauri();
const action = ref<"create" | "restore">("create"),
  busy = ref(false),
  error = ref("");
const copies = ref<Copies>({ rows: [], accounts: [], retention: 5 }),
  libraries = ref<Named[]>([]);
const retention = ref(5),
  prune = ref(false),
  destination = ref("device");
const folder = ref<{ connection: string; path: string }>();
const selectingFolder = computed(() => destination.value === "network");
const selected = ref([...groups]),
  password = ref(""),
  credentials = ref(false),
  encrypt = ref(false);
const report = ref<Report>(),
  mapping = ref<Record<string, string>>({}),
  replace = ref(false),
  confirm = ref(false);
const creating = computed(() => action.value === "create");
const rows = computed(() =>
  groups.filter((k) => !report.value || report.value.categories.includes(k)),
);
const protectedInput = computed(() => (creating.value ? encrypt.value : !!password.value));
const selectedCopy = computed(() => copies.value.rows.find((c) => c.id === destination.value));
const count = (n: number) => n.toLocaleString(locale.value);
const backup = <T>(op: string, args: object = {}) => service<T>("backup", op, args);
let closed = false;
function problem(e: unknown) {
  const key = failureKey(e);
  error.value = t(key);
  notices.post({ key, error: true });
}
function discard(ticket: string) {
  void backup("discard", { ticket }).catch((e) => {
    problem(e);
  });
}
async function run(job: () => Promise<void>) {
  if (busy.value) return;
  busy.value = true;
  error.value = "";
  try {
    await job();
  } catch (e) {
    problem(e);
  } finally {
    busy.value = false;
  }
}
function change(mode: "create" | "restore") {
  action.value = mode;
  folder.value = undefined;
  if (report.value) discard(report.value.ticket);
  report.value = undefined;
  selected.value = [...groups];
  confirm.value = replace.value = encrypt.value = credentials.value = false;
  destination.value = mode === "create" ? "device" : "file";
  password.value = error.value = "";
  prune.value = false;
}
async function refresh() {
  copies.value = await backup<Copies>("list");
  retention.value = copies.value.retention;
  libraries.value = await catalog<Named[]>({ op: "list" });
}
function keep() {
  void run(async () => {
    if (copies.value.rows.length > retention.value && !prune.value) {
      prune.value = true;
      return;
    }
    copies.value = await backup("retain", { count: retention.value });
    prune.value = false;
    notices.post({ key: "tools.saved" });
  });
}
function submit() {
  const network = selectingFolder.value ? folder.value : undefined;
  if (selectingFolder.value && !network) return;
  void run(async () => {
    if (creating.value) {
      const portable = cloud.portable();
      if (!portable) throw Error("version");
      const size = await backup<number>("create", {
        categories: selected.value,
        portable,
        credentials: credentials.value && encrypt.value && selected.value.includes("sync"),
        password: encrypt.value ? password.value : "",
        destination: destination.value,
        folder: network,
      });
      password.value = "";
      credentials.value = false;
      notices.post({ key: "recovery.created", params: { size: bytes(size) } });
      await refresh();
    } else {
      const data = await backup<Report>("inspect", {
        source: destination.value,
        folder: network,
        password: password.value,
      });
      password.value = "";
      if (closed) return discard(data.ticket);
      credentials.value = false;
      report.value = data;
      selected.value = [...data.categories];
      mapping.value = {};
      for (const s of data.shelves)
        mapping.value[s.id] = libraries.value.find((l) => l.id === s.id)?.id ?? "";
    }
  });
}
function restore() {
  void run(async () => {
    if (!report.value) return;
    if (!confirm.value) {
      confirm.value = true;
      return;
    }
    const portable = cloud.portable();
    if (!portable) throw Error("version");
    const active = Object.fromEntries(
      Object.entries(mapping.value).filter(
        ([, id]) => id && (id !== "new" || selected.value.includes("libraries")),
      ),
    );
    const done = await backup<{ applied: number; skipped: number }>("restore", {
      ticket: report.value.ticket,
      portable,
      replace: replace.value,
      categories: selected.value,
      mapping: active,
      credentials: credentials.value && selected.value.includes("sync"),
    });
    change("restore");
    await cloud.recoverPreferences();
    await cloud.load();
    await refresh();
    notices.post({
      key: "recovery.done",
      params: {
        applied: count(done.applied),
        skipped: count(done.skipped),
      },
    });
  });
}
onMounted(() => {
  if (native) void run(refresh);
});
onUnmounted(() => {
  closed = true;
  password.value = "";
  if (report.value) discard(report.value.ticket);
});
</script>
<template>
  <div class="tools">
    <p v-if="!native" class="panel">{{ t("tools.native") }}</p>
    <template v-else>
      <div class="tabs">
        <button
          type="button"
          :data-tip="t('tips.createBackup')"
          :disabled="busy"
          :aria-pressed="creating"
          @click="change('create')"
        >
          {{ t("recovery.create") }}
        </button>
        <button
          type="button"
          :data-tip="t('tips.restoreBackup')"
          :disabled="busy"
          :aria-pressed="!creating"
          @click="change('restore')"
        >
          {{ t("recovery.restore") }}
        </button>
      </div>

      <section class="heading" v-if="report">
        <ShieldCheck />
        <div>
          <h3>{{ t("recovery.preview") }}</h3>
          <p>
            {{ date(report.stamp) }} · {{ t("recovery.format") }} {{ report.version }} ·
            {{ t("recovery.records", { count: count(report.count) }) }}
          </p>
        </div>
      </section>
      <form class="stack" autocomplete="off" @submit.prevent="report ? restore() : submit()">
        <fieldset :disabled="busy || confirm" class="panel">
          <template v-if="!report">
            <label
              >{{ t(creating ? "recovery.destination" : "recovery.source") }}
              <select
                v-model="destination"
                @change="
                  folder = undefined;
                  password = '';
                  credentials = false;
                "
              >
                <option value="device" v-if="creating">{{ t("recovery.device") }}</option>
                <option value="file">{{ t("recovery.file") }}</option>
                <option value="network">{{ t("recovery.network") }}</option>
                <template v-if="!creating">
                  <option v-for="copy in copies.rows" :key="copy.id" :value="copy.id">
                    {{ t(copy.safety ? "recovery.point" : "recovery.device") }} ·
                    {{ date(copy.stamp) }} · {{ bytes(copy.size) }} ·
                    {{ t(copy.encrypted ? "cloud.vault" : "cloud.standard") }}
                  </option>
                </template>
                <option v-for="a in copies.accounts" :key="a.id" :value="`dav:${a.id}`">
                  {{ t("cloud.webdav") }} · {{ a.name }}
                </option>
              </select></label
            >
            <BackupFolder v-if="selectingFolder" v-model="folder" :creating="creating" />
            <p v-else-if="destination.startsWith('dav:')">{{ t("recovery.dav") }}</p>
            <label class="check" v-if="creating" :data-tip="t('tips.encrypt')"
              ><input
                type="checkbox"
                v-model="encrypt"
                @change="
                  password = '';
                  credentials = false;
                "
              >{{ t("recovery.encrypt") }}</label
            >
            <label v-if="!creating || encrypt"
              >{{ t(creating ? "cloud.passphrase" : "recovery.unlock") }}
              <input
                autocomplete="new-password"
                type="password"
                minlength="12"
                maxlength="1024"
                v-model="password"
                :required="creating || !!selectedCopy?.encrypted"
              ></label
            >
            <p v-if="creating">{{ t(encrypt ? "cloud.lost" : "recovery.plain") }}</p>
          </template>
          <template v-else>
            <h3 v-if="report.shelves.length">{{ t("recovery.map") }}</h3>
            <p>{{ t("recovery.match") }}</p>
            <div v-for="s in report.shelves" :key="s.id" class="stack">
              <label
                >{{ s.name }} · {{ t("recovery.records", { count: count(s.count) }) }}
                <select v-model="mapping[s.id]">
                  <option value="">{{ t("recovery.skip") }}</option>
                  <option v-for="l in libraries" :value="l.id" :key="l.id">{{ l.name }}</option>
                  <option v-if="selected.includes('libraries')" value="new">
                    {{ t("recovery.new") }}
                  </option>
                </select></label
              >
              <small v-if="s.server">{{ s.server }}</small>
              <small v-if="mapping[s.id] === s.id && s.missing">{{
                t("recovery.missing", { count: count(s.missing) })
              }}</small>
            </div>
          </template>
          <template v-if="creating || report">
            <h3>{{ t("recovery.include") }}</h3>
            <div class="fields">
              <label v-for="g in rows" class="check" :key="g"
                ><input
                  type="checkbox"
                  v-model="selected"
                  :value="g"
                  @change="credentials = false"
                >{{ t(`recovery.categories.${g}`) }}</label
              >
            </div>
            <p>{{ t("recovery.excluded") }}</p>
            <label
              v-if="selected.includes('sync') && (creating ? protectedInput : report?.credentials)"
              class="check"
              ><input type="checkbox" v-model="credentials">{{
                t(creating ? "recovery.secrets" : "recovery.accept")
              }}</label
            >
            <p v-if="selected.includes('sync')">{{ t("recovery.login") }}</p>
          </template>
          <template v-if="report">
            <label
              >{{ t("recovery.policy") }}
              <select v-model="replace">
                <option :value="false">{{ t("recovery.merge") }}</option>
                <option :value="true">{{ t("recovery.replace") }}</option>
              </select>
            </label>
            <p :class="{ warning: replace }">
              {{ t(replace ? "recovery.risk" : "recovery.preserve") }}
            </p>
          </template>
        </fieldset>
        <p v-if="error" class="warning" role="alert">{{ error }}</p>
        <p v-if="busy" role="status">{{ t("read.loading") }}</p>
        <p v-if="confirm" class="warning">{{ t("recovery.confirm") }}</p>
        <div class="rowbar">
          <button
            class="action"
            :disabled="
              busy ||
              (!report && selectingFolder && !folder) ||
              ((creating || !!report) && !selected.length)
            "
            type="submit"
          >
            <Archive v-if="creating" /><RotateCcw v-else-if="report" /><Download v-else />
            {{
              t(
                creating
                  ? "recovery.create"
                  : !report
                    ? "recovery.inspect"
                    : confirm
                      ? "recovery.confirmButton"
                      : "recovery.restore",
              )
            }}
          </button>
          <button
            v-if="report"
            type="button"
            class="quiet"
            :disabled="busy"
            @click="confirm ? (confirm = false) : change('restore')"
          >
            {{ t("cancel") }}
          </button>
        </div>
      </form>
      <form class="panel" v-if="!report" @submit.prevent="keep">
        <div class="rowbar">
          <LockKeyhole />
          <h3>{{ t("recovery.retention") }}</h3>
        </div>
        <p>{{ t("recovery.retentionHelp", { count: count(copies.rows.length) }) }}</p>
        <label
          >{{ t("recovery.limit")
          }}<input
            type="number"
            min="1"
            max="20"
            required
            v-model.number="retention"
            @input="prune = false"
          ></label
        >
        <p v-if="prune" class="warning">{{ t("recovery.prune") }}</p>
        <div class="rowbar">
          <button type="submit" class="quiet" :disabled="busy || retention === copies.retention">
            {{ t(prune ? "cloud.forget" : "tools.save") }}
          </button>
        </div>
      </form>
    </template>
  </div>
</template>
