<script setup lang="ts">
import { onMounted, ref } from "vue";
import { type Account, useCloud } from "../sync/cloud";
import { useLabels } from "../tools/service";
import { recentFailure } from "./monitor";

defineProps<{ network?: string }>();
const { t, date, failure, locale } = useLabels();
const cloud = useCloud(),
  busy = ref(false),
  error = ref(""),
  notice = ref(false);
const errors = (a: Account) => a.events.filter((e) => recentFailure(e.result));
const message = (code?: string) => (code ? t(`cloud.result.${code}`) : t("cloud.never"));
const count = (n?: number) => (n === undefined ? t("unavailable") : n.toLocaleString(locale.value));
async function rebuild(show = true) {
  busy.value = true;
  error.value = "";
  notice.value = false;
  try {
    await cloud.load();
    notice.value = show;
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
  }
}
onMounted(() => rebuild(false));
const metrics = ["uploaded", "downloaded", "bytes"] as const;
</script>
<template>
  <section class="panel">
    <h3>{{ t("dev.synchronization") }}</h3>
    <p>{{ t("dev.network") }} · {{ network ? t(`dev.link.${network}`) : t("unavailable") }}</p>
    <div class="rowbar">
      <button class="quiet" type="button" :disabled="busy || !!cloud.running" @click="rebuild()">
        {{ t("dev.index") }}
      </button>
      <a class="quiet" href="#settings/sync">{{ t("cloud.accounts") }}</a>
    </div>
    <p>{{ t("dev.syncHelp") }}</p>
    <p v-if="error || cloud.error" role="alert">{{ error || message(cloud.error) }}</p>
    <p v-if="notice" role="status">{{ t("dev.indexed") }}</p>
    <p v-if="!cloud.accounts.length && !busy">{{ t("dev.noAccount") }}</p>
    <article class="stack" v-for="a in cloud.accounts" :key="a.config.id">
      <h4>{{ t(`cloud.${a.config.provider}`) }} · {{ a.config.name }}</h4>
      <p role="status">{{ message(a.report.result) }}</p>
      <dl class="facts">
        <div>
          <dt>{{ t("cloud.test") }}</dt>
          <dd>{{ message(a.events.find((e) => e.probe)?.result) }}</dd>
        </div>
        <div>
          <dt>{{ t("cloud.success") }}</dt>
          <dd>{{ a.success ? date(a.success) : t("cloud.never") }}</dd>
        </div>
        <div>
          <dt>{{ t("cloud.pending") }}</dt>
          <dd>{{ count(a.pending) }} {{ a.requested ? t("cloud.queued") : "" }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.conflicts") }}</dt>
          <dd>{{ count(a.conflicts.length + a.missing.length) }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.failed") }}</dt>
          <dd>{{ count(errors(a).length) }}</dd>
        </div>
        <div>
          <dt>{{ t("dev.lastError") }}</dt>
          <dd>{{ message(errors(a)[0]?.result) }}</dd>
        </div>
        <div>
          <dt>{{ t("cloud.retries") }}</dt>
          <dd>{{ count(a.report.retries) }}</dd>
        </div>
        <div>
          <dt>{{ t("cloud.duration") }}</dt>
          <dd>{{ count(a.report.duration) }}</dd>
        </div>
        <div v-for="key in metrics" :key="key">
          <dt>{{ t(`cloud.${key}`) }}</dt>
          <dd>{{ count(a.report.metrics?.[key]) }}</dd>
        </div>
      </dl>
      <div class="rowbar">
        <button
          class="quiet"
          type="button"
          :disabled="!!cloud.running || busy || a.needsLogin"
          @click="cloud.sync(a.config.id, true)"
        >
          {{ t("cloud.test") }}
        </button>
        <button
          class="action"
          type="button"
          :disabled="!!cloud.running || busy || !a.config.enabled || a.needsLogin"
          @click="cloud.sync(a.config.id)"
        >
          {{ t(recentFailure(a.report.result) && !a.events[0]?.probe ? "dev.retry" : "cloud.run") }}
        </button>
      </div>
    </article>
  </section>
</template>
