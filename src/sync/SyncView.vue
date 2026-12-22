<script setup lang="ts">
import {
  ArrowLeft,
  Cloud,
  CloudCheck,
  Plus,
  RefreshCw,
  Server,
  Settings2,
  ShieldCheck,
} from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, nextTick, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { type CloudConnection, catalog, type Library, listConnections } from "../catalog";
import { davAddress } from "../davAddress";
import { type Account, bridge, categories, newProfile, type Profile, useCloud } from "./cloud";

const { t, te, locale } = useI18n();
const cloud = useCloud(),
  native = isTauri();
const libraries = ref<Library[]>([]);
const config = ref<Profile>();
const choices = ref<CloudConnection[]>([]);
const connection = ref("");
function selectConnection() {
  const item = choices.value.find((c) => c.id === connection.value);
  const p = config.value;
  if (!p) return;
  p.provider = item?.provider ?? "webdav";
  p.server = "";
  p.directory = "";
  secret.value.user = "";
  secret.value.password = "";
}
const confirm = ref("");
const secret = ref({ user: "", password: "", passphrase: "" });
const saving = ref(false);
const needsLogin = computed(
  () =>
    !config.value?.id || cloud.accounts.find((a) => a.config.id === config.value?.id)?.needsLogin,
);
const busy = computed(() => !!cloud.running || saving.value);
const selected = ref<Record<string, string>>({});
const top = ref<HTMLElement>();
const decisions = (merge: boolean) => (merge ? ["local", "remote", "merge"] : ["local", "remote"]);
const controls = ["startup", "resume", "onClose", "wifi", "mobile"] as const;
const metrics = ["uploaded", "downloaded", "bytes"] as const;
function message(code?: string) {
  return code && te(`cloud.result.${code}`)
    ? t(`cloud.result.${code}`)
    : t("cloud.result.database");
}
function stamp(ms?: number | null) {
  return ms
    ? new Date(ms).toLocaleString(locale.value, { dateStyle: "medium", timeStyle: "short" })
    : t("cloud.never");
}
function library(id: string) {
  return libraries.value.find((l) => l.id === id)?.name;
}
function edit(p?: Profile) {
  connection.value = "";
  secret.value = { user: "", password: "", passphrase: "" };
  cloud.error = "";
  config.value = p
    ? { ...p, categories: [...p.categories] }
    : newProfile(
        libraries.value.find((l) => !cloud.accounts.some((a) => a.config.library === l.id))?.id,
      );
  confirm.value = "";
  void nextTick().then(() => top.value?.scrollIntoView({ block: "start" }));
}
function stop() {
  config.value = undefined;
  connection.value = "";
  secret.value = { user: "", password: "", passphrase: "" };
  void nextTick().then(() => top.value?.scrollIntoView({ block: "start" }));
}
function completeServer() {
  const p = config.value;
  if (p && !p.id && !connection.value) p.server = davAddress(p.server);
}
function saveAccount() {
  completeServer();
  if (
    !connection.value &&
    !config.value?.id &&
    !/^https:\/\/[^/]/i.test(config.value?.server ?? "")
  ) {
    cloud.error = "url";
    return;
  }
  return mutate("save", {
    config: config.value,
    secret: secret.value,
    connection: connection.value || undefined,
  });
}
async function mutate(op: string, args: object) {
  saving.value = true;
  cloud.error = "";
  try {
    await bridge(op, args);
    if (op === "save") stop();
    confirm.value = "";
    await cloud.load();
  } catch (e) {
    cloud.error = cloud.code(e);
  } finally {
    saving.value = false;
  }
}
function toggle(k: (typeof controls)[number]) {
  const p = config.value;
  if (!p) return;
  if (k === "wifi" && p.wifi) p.mobile = false;
  if (k === "mobile" && p.mobile) p.wifi = false;
}
function candidates(a: Account, remote: Account["missing"][number]) {
  return (a.files ?? [])
    .filter((f) => f.identity.format === remote.format)
    .map((f) => ({
      ...f,
      likely: !!(
        (remote.identifier && remote.identifier === f.identity.identifier) ||
        (remote.work && remote.work === f.identity.work)
      ),
    }))
    .sort((a, b) => Number(b.likely) - Number(a.likely));
}
function review(a: Account, key: string, fingerprint?: string) {
  const [kind, identity] = key.split(":");
  const file = a.files?.find((f) => f.identity.fingerprint === (fingerprint ?? identity));
  return [t(`cloud.categories.${kind}.name`), file?.title ?? identity?.slice(0, 12)].join(" · ");
}
function info(summary: unknown) {
  if (typeof summary === "number") return summary.toLocaleString(locale.value);
  if (!summary || typeof summary !== "object") return "";
  return Object.entries(summary)
    .map(([key, v]) => {
      const value =
        typeof v === "number"
          ? ["started", "ended"].includes(key)
            ? stamp(v)
            : v.toLocaleString(
                locale.value,
                ["fraction", "furthest"].includes(key)
                  ? { style: "percent", maximumFractionDigits: 1 }
                  : undefined,
              )
          : String(v);
      return `${t(`cloud.field.${key}`)} ${value}`;
    })
    .join(" · ");
}
onMounted(async () => {
  if (!native) return;
  try {
    libraries.value = await catalog<Library[]>({ op: "list" });
    await cloud.load();
    choices.value = (await listConnections()).filter((item) => item.canSync);
  } catch (e) {
    cloud.error = cloud.code(e);
  }
});
</script>
<template>
  <div class="cloud" ref="top">
    <p class="panel" v-if="!native">{{ t("cloud.preview") }}</p>
    <template v-else>
      <p v-if="cloud.error" role="alert" class="warning">{{ message(cloud.error) }}</p>
      <form class="cloud" v-if="config" @submit.prevent="saveAccount" autocomplete="off">
        <div class="actions">
          <button type="button" class="soft" :disabled="busy" @click="stop">
            <ArrowLeft />{{ t("cancel") }}
          </button>
          <h2>{{ t(config.id ? "cloud.edit" : "cloud.add") }}</h2>
        </div>
        <section class="panel">
          <h3><Server />{{ t("cloud.account") }}</h3>
          <p>{{ t("cloud.binding") }}</p>
          <label v-if="!config.id && choices.length"
            >{{ t("connectionsUi.choose") }}
            <select v-model="connection" @change="selectConnection">
              <option value="">{{ t("connectionsUi.manual") }}</option>
              <option v-for="item in choices" :key="item.id" :value="item.id">
                {{ item.name }} · {{ t(`net.providers.${item.provider}`) }}
              </option>
            </select>
          </label>
          <p v-if="connection">{{ t("connectionsUi.syncHint") }}</p>
          <div class="fields">
            <label
              >{{ t("cloud.name")
              }}<input required maxlength="80" v-model.trim="config.name"></label
            >
            <label v-if="!connection"
              >{{ t("cloud.provider")
              }}<select v-model="config.provider" :disabled="!!config.id">
                <option value="webdav">{{ t("cloud.webdav") }}</option>
                <option value="nextcloud">{{ t("cloud.nextcloud") }}</option>
              </select></label
            >
            <label v-if="!connection"
              >{{ t("cloud.server")
              }}<input
                type="text"
                inputmode="url"
                autocapitalize="off"
                spellcheck="false"
                maxlength="1024"
                required
                @blur="completeServer"
                :disabled="!!config.id"
                v-model.trim="config.server"
              ></label
            >
            <label
              >{{ t("cloud.directory")
              }}<input :disabled="!!config.id" v-model.trim="config.directory"></label
            >
            <label
              >{{ t("cloud.profile")
              }}<input
                required
                pattern="[a-zA-Z0-9_\-]+"
                maxlength="64"
                :disabled="!!config.id"
                v-model.trim="config.profile"
              ></label
            >
            <label
              >{{ t("journal.library")
              }}<select required v-model="config.library" :disabled="!!config.id">
                <option v-for="l in libraries" :value="l.id" :key="l.id">{{ l.name }}</option>
              </select></label
            >
          </div>
          <p v-if="!connection">
            {{ t(config.provider === "nextcloud" ? "cloud.nextHint" : "cloud.webHint") }}
          </p>
          <p v-if="config.id && !needsLogin">{{ t("cloud.unchanged") }}</p>
          <div class="fields" v-if="!connection">
            <label v-if="needsLogin"
              >{{ t("cloud.user")
              }}<input
                required
                maxlength="256"
                v-model.trim="secret.user"
                autocomplete="off"
              ></label
            >
            <label
              >{{ t("cloud.password")
              }}<input
                type="password"
                :required="needsLogin"
                maxlength="1024"
                v-model="secret.password"
                autocomplete="new-password"
              ></label
            >
          </div>
          <label class="check"
            ><input type="checkbox" v-model="config.encrypted" :disabled="!!config.id">{{
              t("cloud.encrypt")
            }}</label
          >
          <template v-if="config.encrypted">
            <label
              >{{ t("cloud.passphrase")
              }}<input
                type="password"
                autocomplete="new-password"
                minlength="12"
                maxlength="1024"
                :required="needsLogin"
                v-model="secret.passphrase"
              ></label
            >
            <p>{{ t("cloud.lost") }}</p>
          </template>
          <p v-else>{{ t("cloud.plain") }}</p>
        </section>
        <section class="panel">
          <h3><RefreshCw />{{ t("cloud.when") }}</h3>
          <label class="check"
            ><input type="checkbox" v-model="config.enabled">{{ t("cloud.enabled") }}</label
          >
          <div class="fields">
            <label
              >{{ t("cloud.timeout")
              }}<input
                required
                min="5"
                max="120"
                type="number"
                v-model.number="config.timeout"
              ></label
            >
            <label
              >{{ t("cloud.interval")
              }}<input
                required
                min="0"
                max="1440"
                type="number"
                v-model.number="config.interval"
              ></label
            >
          </div>
          <div class="fields">
            <label v-for="k in controls" :key="k" class="check"
              ><input type="checkbox" v-model="config[k]" @change="toggle(k)">{{
                t(`cloud.${k}`)
              }}</label
            >
          </div>
          <p>{{ t("cloud.timing") }}</p>
        </section>
        <section class="panel">
          <h3><ShieldCheck />{{ t("cloud.share") }}</h3>
          <p>{{ t("cloud.privacy") }}</p>
          <label v-for="k in categories" :key="k" class="check kind">
            <input type="checkbox" :value="k" v-model="config.categories">
            <span
              >{{ t(`cloud.categories.${k}.name`)
              }}<small>{{ t(`cloud.categories.${k}.help`) }}</small></span
            >
          </label>
        </section>
        <div class="actions">
          <button type="submit" class="action" :disabled="busy || !config.categories.length">
            {{ t("cloud.save") }}
          </button>
          <button type="button" class="soft" :disabled="busy" @click="stop">
            {{ t("cancel") }}
          </button>
        </div>
        <p v-if="cloud.error" role="alert">{{ message(cloud.error) }}</p>
      </form>
      <template v-else>
        <section class="intro">
          <Cloud aria-hidden="true" />
          <div>
            <h2>{{ t("cloud.accounts") }}</h2>
            <p>{{ t("cloud.intro") }}</p>
          </div>
          <button
            class="action"
            type="button"
            v-if="libraries.length"
            :disabled="busy"
            @click="edit()"
          >
            <Plus />{{ t("cloud.add") }}
          </button>
          <a class="action" href="#libraries" v-else>{{ t("cloud.makeLibrary") }}</a>
        </section>
        <article class="panel" v-for="a in cloud.accounts" :key="a.config.id">
          <div class="actions">
            <h2><CloudCheck v-if="a.success" /><Server v-else />{{ a.config.name }}</h2>
            <button type="button" class="soft" :disabled="busy" @click="edit(a.config)">
              <Settings2 />{{ t("cloud.edit") }}
            </button>
          </div>
          <p>
            {{ t(`cloud.${a.config.provider}`) }} · {{ a.config.profile }} ·
            {{ library(a.config.library) }} ·
            {{ t(a.config.encrypted ? "cloud.vault" : "cloud.standard") }}
          </p>
          <div class="actions">
            <strong>{{ t(a.config.enabled ? "cloud.enabled" : "cloud.off") }}</strong>
            <span>{{ t("cloud.pending") }} {{ a.pending.toLocaleString(locale) }}</span>
            <strong v-if="a.requested">{{ t("cloud.queued") }}</strong>
          </div>
          <p>{{ t("cloud.success") }} {{ stamp(a.success) }}</p>
          <p v-if="a.needsLogin">{{ t("recovery.login") }}</p>
          <p v-if="a.scheduleError" role="alert">{{ message("schedule") }}</p>
          <p v-if="a.report.result" role="status">{{ message(a.report.result) }}</p>
          <div class="actions">
            <button
              type="button"
              class="action"
              :disabled="busy || !a.config.enabled"
              @click="cloud.sync(a.config.id)"
            >
              <RefreshCw />{{ t("cloud.run") }}
            </button>
            <button
              type="button"
              class="soft"
              :disabled="busy"
              @click="cloud.sync(a.config.id, true)"
            >
              {{ t("cloud.test") }}
            </button>
            <button
              type="button"
              class="soft"
              v-if="cloud.running === a.config.id"
              @click="bridge('cancel')"
            >
              {{ t("cancel") }}
            </button>
          </div>
          <section v-if="a.conflicts.length || a.missing.length" class="cloud">
            <h3>
              {{ t("cloud.review") }} ·
              {{ (a.conflicts.length + a.missing.length).toLocaleString(locale) }}
            </h3>
            <p>{{ t("cloud.reviewHint") }}</p>
            <div class="review" v-for="c in a.conflicts" :key="c.key">
              <strong>{{ review(a, c.key, c.fingerprint) }}</strong>
              <p>
                {{ t("cloud.here") }} · {{ stamp(c.here) }} ·
                {{ c.local_deleted ? t("cloud.deleted") : info(c.local_summary) }}
              </p>
              <p>
                {{ t("cloud.there") }} · {{ stamp(c.there) }} ·
                {{ c.remote_deleted ? t("cloud.deleted") : info(c.remote_summary) }}
              </p>
              <p v-if="c.key.startsWith('progress:')">
                {{ t("cloud.latest") }} · <strong>{{ t(`cloud.${c.preferred}`) }}</strong>
              </p>
              <div class="actions">
                <button
                  class="soft"
                  type="button"
                  v-for="choice in decisions(c.merge)"
                  :aria-pressed="c.choice === choice"
                  :key="choice"
                  :disabled="busy"
                  @click="
                    mutate('choose', { id: a.config.id, key: c.key, revision: c.revision, choice })
                  "
                >
                  {{ t(`cloud.${choice}`) }}
                </button>
              </div>
            </div>
            <div class="review" v-for="m in a.missing" :key="m.fingerprint">
              <strong
                >{{ t("cloud.edition") }} · {{ m.format }} ·
                {{ m.fingerprint.slice(0, 12) }}</strong
              >
              <p>{{ t("cloud.editionHint") }}</p>
              <label
                >{{ t("cloud.file")
                }}<select v-model="selected[m.fingerprint]">
                  <option v-for="f in candidates(a, m)" :key="f.id" :value="f.id">
                    {{ f.title }} · {{ f.identity.fingerprint.slice(0, 12) }}
                    {{ f.likely ? t("cloud.likely") : "" }}
                  </option>
                </select></label
              >
              <button
                type="button"
                class="soft"
                :disabled="busy || !selected[m.fingerprint]"
                @click="
                  mutate('link', {
                    id: a.config.id,
                    fingerprint: m.fingerprint,
                    file: selected[m.fingerprint],
                  })
                "
              >
                {{ t("cloud.link") }}
              </button>
            </div>
          </section>
          <details>
            <summary>{{ t("cloud.diagnostics") }}</summary>
            <dl v-if="a.report.metrics">
              <dt>{{ t("cloud.duration") }}</dt>
              <dd>{{ a.report.duration?.toLocaleString(locale) }}</dd>
              <template v-for="metric in metrics" :key="metric">
                <dt>{{ t(`cloud.${metric}`) }}</dt>
                <dd>{{ a.report.metrics[metric].toLocaleString(locale) }}</dd>
              </template>
              <dt>{{ t("cloud.retries") }}</dt>
              <dd>{{ a.report.retries?.toLocaleString(locale) }}</dd>
              <dt>{{ t("cloud.http") }}</dt>
              <dd>{{ a.report.http ?? t("unavailable") }}</dd>
            </dl>
            <p v-if="!a.events.length">{{ t("cloud.never") }}</p>
            <ol>
              <li v-for="(event, i) in a.events" :key="i">
                {{ stamp(event.at) }} · {{ message(event.result) }} {{ event.http ?? "" }} ·
                {{ t("cloud.retries") }} {{ event.retries.toLocaleString(locale) }}
              </li>
            </ol>
          </details>
          <div class="actions">
            <button
              type="button"
              class="soft"
              :disabled="busy"
              v-if="confirm !== a.config.id"
              @click="confirm = a.config.id"
            >
              {{ t("cloud.remove") }}
            </button>
            <template v-else>
              <p>{{ t("cloud.removeHint") }}</p>
              <button class="soft" type="button" @click="confirm = ''">{{ t("cancel") }}</button>
              <button
                class="action"
                type="button"
                :disabled="busy"
                @click="mutate('remove', { id: a.config.id })"
              >
                {{ t("cloud.forget") }}
              </button>
            </template>
          </div>
        </article>
      </template>
    </template>
  </div>
</template>
<style scoped>
.cloud,
.cloud .panel,
.intro,
.review,
.cloud label {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: var(--gap);
  min-width: 0;
  align-content: start;
  overflow-wrap: anywhere;
}
.cloud .panel,
.intro {
  padding: clamp(0.9rem, 2vw, 1.5rem);
}
.intro {
  background: var(--selected);
  border-radius: var(--large);
  justify-items: start;
}
.intro > svg {
  width: 2.4rem;
  height: 2.4rem;
  color: var(--primary);
}
.cloud h2,
.cloud h3,
.actions,
.cloud .check,
.soft {
  display: flex;
  align-items: center;
  gap: 0.65rem;
}
.cloud h2,
.actions {
  flex-wrap: wrap;
}
.actions h2 {
  flex: 1;
}
.cloud .soft,
.cloud input:not([type="checkbox"]),
.cloud select {
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--surface);
  color: var(--ink);
  padding: 0.65rem 0.85rem;
  font: inherit;
  min-height: var(--tap);
  min-width: 0;
  max-width: 100%;
}
.cloud .soft[aria-pressed="true"],
.cloud .soft:hover {
  background: var(--selected);
  border-color: var(--primary);
}
.cloud p,
.cloud small {
  color: var(--secondary);
}
.cloud small {
  display: block;
  font-weight: 400;
  margin-top: 0.25rem;
}
.cloud label {
  font-weight: 600;
  gap: 0.35rem;
}
.cloud .check {
  min-height: var(--tap);
  gap: 0.8rem;
}
.cloud input[type="checkbox"] {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  accent-color: var(--primary);
}
.fields {
  display: grid;
  gap: var(--gap);
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
}
.kind,
.review,
.cloud li {
  border-top: 1px solid var(--line);
  padding: 0.6rem 0;
}
.cloud summary {
  font-weight: 600;
  cursor: pointer;
  padding-block: 0.6rem;
  color: var(--primary);
}
.cloud dl {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 0.5rem;
}
.cloud ol {
  list-style: none;
  padding: 0;
  max-height: 17rem;
  overflow: auto;
}
.cloud dd {
  margin: 0;
  font-weight: 600;
}
</style>
