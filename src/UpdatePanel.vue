<script setup lang="ts">
import { CheckCircle2, Download, ExternalLink, RefreshCw } from "@lucide/vue";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { repository, version } from "../package.json";

interface Offer {
  version: string;
  preview: boolean;
  package: { name: string; digest: string; size: number } | null;
}

const { t, te, locale } = useI18n();
const native = isTauri();
const previews = ref(version.includes("-"));
const token = ref("");
const offer = ref<Offer | null>();
const busy = ref<"check" | "download" | "cancel" | "install" | null>(null);
const error = ref("");
const result = ref<"saved" | "cancelled" | "ready" | "opened" | "">("");
const preparing = ref(false);
const bytes = ref(0);
const file = computed(() => offer.value?.package);
const installable = computed(() => file.value?.name.endsWith("-android-arm64-signed.apk"));
const percent = computed(() =>
  Math.min(bytes.value / (file.value?.size || 1), 1).toLocaleString(locale.value, {
    style: "percent",
  }),
);
let timer: number | undefined;
function reset() {
  error.value = "";
  result.value = "";
  offer.value = undefined;
}
watch([previews, token], reset);
function fail(reason: unknown) {
  const key = `updates.errors.${String(reason)}`;
  error.value = te(key) ? key : "updates.errors.network";
}
async function check() {
  if (busy.value) return;
  reset();
  busy.value = "check";
  try {
    offer.value = await invoke<Offer | null>("updates", {
      request: { op: "check", token: token.value.trim(), previews: previews.value },
    });
  } catch (reason) {
    fail(reason);
  } finally {
    busy.value = null;
  }
}
async function download(prepare: boolean) {
  if (busy.value || !offer.value?.package) return;
  preparing.value = prepare;
  busy.value = "download";
  error.value = result.value = "";
  bytes.value = 0;
  timer = window.setInterval(async () => {
    try {
      const n = await invoke<number>("updates", { request: { op: "progress" } });
      if (busy.value === "download") bytes.value = n;
    } catch {
      clearInterval(timer);
    }
  }, 400);
  try {
    const saved = await invoke<boolean>("updates", {
      request: {
        op: "download",
        prepare,
        token: token.value.trim(),
        previews: previews.value,
        version: offer.value.version,
        digest: offer.value.package.digest,
      },
    });
    result.value = saved ? (prepare ? "ready" : "saved") : "cancelled";
  } catch (reason) {
    if (reason === "cancelled") result.value = "cancelled";
    else fail(reason);
  } finally {
    clearInterval(timer);
    busy.value = null;
  }
}
async function install() {
  if (busy.value || !file.value) return;
  busy.value = "install";
  error.value = "";
  result.value = "ready";
  try {
    await invoke("updates", { request: { op: "install", digest: file.value.digest } });
    result.value = "opened";
  } catch (reason) {
    if (reason === "expired" || reason === "integrity" || reason === "incompatible") {
      result.value = "";
    }
    fail(reason);
  } finally {
    busy.value = null;
  }
}
async function cancel() {
  if (busy.value !== "download") return;
  busy.value = "cancel";
  try {
    await invoke("updates", { request: { op: "cancel" } });
  } catch (reason) {
    fail(reason);
  }
}
onBeforeUnmount(() => {
  clearInterval(timer);
  void cancel();
  token.value = "";
});
function releases(event: MouseEvent) {
  if (!native) return;
  event.preventDefault();
  void invoke("project_link", { page: "releases" }).catch(() => {
    error.value = "updates.errors.browser";
  });
}
</script>
<template>
  <section class="updates" aria-labelledby="updates-title">
    <div class="update-row">
      <h2 id="updates-title">{{ t("updates.title") }}</h2>
      <button
        v-if="native"
        type="button"
        class="action"
        :data-tip="t('updates.privacy')"
        :disabled="!!busy"
        @click="check"
      >
        <RefreshCw aria-hidden="true" />{{
          t(busy === "check" ? "updates.checking" : "updates.check")
        }}
      </button>
    </div>
    <template v-if="native">
      <p>{{ t("updates.privacy") }}</p>
      <label class="preview-choice">
        <input type="checkbox" v-model="previews" :disabled="!!busy">
        {{ t("updates.previews") }}
      </label>
      <details>
        <summary>{{ t("updates.private") }}</summary>
        <label
          >{{ t("updates.token") }}
          <input
            type="password"
            maxlength="512"
            v-model="token"
            autocomplete="off"
            spellcheck="false"
            :disabled="!!busy"
          >
        </label>
        <small>{{ t("updates.scope") }}</small>
      </details>
      <div role="status" aria-live="polite">
        <p v-if="offer === null" class="update-row">
          <CheckCircle2 aria-hidden="true" />{{ t("updates.current", { version }) }}
        </p>
        <template v-if="offer">
          <strong
            >{{ t("updates.available", { version: offer.version }) }}{{
              offer.preview ? t("updates.beta") : ""
            }}</strong
          >
          <div class="update-file" v-if="file">
            <small>{{
              t("updates.file", {
                name: file.name,
                size: (file.size / 1048576).toLocaleString(locale, { maximumFractionDigits: 1 }),
              })
            }}</small>
            <p v-if="result === 'saved'">{{ t("updates.saved") }}</p>
            <template v-else-if="result === 'ready' || result === 'opened'">
              <p>{{ t(result === "opened" ? "updates.opened" : "updates.ready") }}</p>
              <button type="button" class="action" :disabled="!!busy" @click="install">
                {{ t(busy === "install" ? "updates.installing" : "updates.install") }}
              </button>
            </template>
            <template v-else-if="busy">
              <progress
                :value="bytes"
                :max="file.size"
                :aria-label="t('updates.download')"
              ></progress>
              <div class="update-row">
                <span>{{
                  t(
                    busy === "cancel"
                      ? "updates.cancelling"
                      : bytes >= file.size
                        ? preparing
                          ? "updates.verifying"
                          : "updates.saving"
                        : "updates.fetching",
                    { percent },
                  )
                }}</span>
                <button
                  type="button"
                  class="action"
                  :disabled="busy !== 'download'"
                  @click="cancel"
                >
                  {{ t("cancel") }}
                </button>
              </div>
            </template>
            <div v-else class="update-row">
              <button type="button" class="action" @click="download(!!installable)">
                <Download aria-hidden="true" />{{ t("updates.download") }}
              </button>
              <button v-if="installable" type="button" class="action" @click="download(false)">
                {{ t("updates.saveApk") }}
              </button>
            </div>
            <small v-if="file.name.endsWith('-debug.apk')">{{ t("updates.debug") }}</small>
            <p v-if="result === 'cancelled'">{{ t("updates.cancelled") }}</p>
          </div>
          <p v-else>{{ t("updates.noPackage") }}</p>
        </template>
      </div>
      <p v-if="error" role="alert" class="warning">{{ t(error) }}</p>
    </template>
    <p v-else>{{ t("updates.previewOnly") }}</p>
    <a :href="`${repository}/releases`" target="_blank" rel="noopener noreferrer" @click="releases">
      {{ t("updates.releases") }} <ExternalLink aria-hidden="true" />
    </a>
  </section>
</template>
<style scoped>
.updates {
  width: min(100%, 38rem);
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.6rem;
  padding: var(--gap);
  text-align: left;
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius);
}
.options > .updates {
  width: 100%;
  margin-bottom: var(--gap);
}
.update-row,
.preview-choice,
.updates a {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}
.update-row {
  flex-wrap: wrap;
  justify-content: space-between;
}
.update-file {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.7rem;
  margin-top: 0.4rem;
}
.preview-choice,
.updates a {
  min-height: var(--tap);
}
.updates a {
  color: var(--primary);
  text-decoration: underline;
  justify-self: start;
}
.updates small,
.updates p {
  color: var(--secondary);
}
.updates .action {
  justify-self: start;
  max-width: 100%;
  font-size: 0.95rem;
  padding-inline: 1rem;
}
.updates progress,
.updates input[type="password"] {
  width: 100%;
  min-width: 0;
  accent-color: var(--primary);
}
.updates input[type="password"] {
  display: block;
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--background);
  min-height: var(--tap);
  padding: 0.5rem;
}
.updates [role="status"]:empty {
  display: none;
}
</style>
