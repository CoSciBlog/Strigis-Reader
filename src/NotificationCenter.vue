<script setup lang="ts">
import {
  Bell,
  BellOff,
  CheckCircle2,
  CircleAlert,
  Cloud,
  Download,
  RefreshCw,
  X,
} from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { catalog } from "./catalog";
import { useDirectory } from "./directory";
import { useNotifications } from "./notifications";
import { usePreferences } from "./preferences";
import ReportDetails from "./ReportDetails.vue";
import { useCloud } from "./sync/cloud";
import TransferJobs from "./tools/TransferJobs.vue";

const props = defineProps<{ route: string }>();
const notices = useNotifications();
const directory = useDirectory();
const prefs = usePreferences();
const cloud = useCloud();
const { t, te, locale } = useI18n();
const panel = ref<HTMLDialogElement>();
const closeButton = ref<HTMLButtonElement>();
const trigger = ref<HTMLButtonElement>();
const scanning = computed(
  () =>
    directory.updating || (directory.activeScan?.download === undefined && directory.activeScan),
);
const scanName = computed(
  () => directory.libraries.find((l) => l.id === directory.activeScan?.library)?.name,
);
const syncing = computed(
  () => cloud.running || cloud.pending || cloud.reviews || cloud.accounts.some((a) => a.requested),
);
const active = computed(
  () => !!(scanning.value || directory.waiting || directory.jobs.length || syncing.value),
);
const count = computed(() => notices.unread);
const label = computed(() =>
  [
    t("inbox.title"),
    count.value ? t("inbox.unread", count.value) : "",
    active.value ? t("inbox.active") : "",
  ]
    .filter(Boolean)
    .join(" · "),
);
watch(
  () => prefs.issue,
  (key) => {
    if (key) notices.post({ key, error: true });
  },
  { immediate: true },
);
watch(
  () => directory.issue,
  (issue) => {
    if (issue)
      notices.post({
        key: "inbox.downloadError",
        error: true,
        link: { href: "#settings/storage", label: "transfer.title" },
      });
  },
);
watch(
  () => cloud.error,
  (error) => {
    if (error)
      notices.post({
        key: te(`cloud.result.${error}`) ? `cloud.result.${error}` : "cloud.result.database",
        error: true,
        link: { href: "#settings/sync", label: "sync" },
      });
  },
);
function open() {
  panel.value?.showModal();
  notices.show(true);
  closeButton.value?.focus();
}
function close() {
  panel.value?.close();
  notices.show(false);
  trigger.value?.focus({ preventScroll: true });
}
watch(
  () => props.route,
  () => {
    if (notices.open) close();
  },
);
function remove(id?: number) {
  notices.dismiss(id);
  closeButton.value?.focus({ preventScroll: true });
}
async function cancel() {
  if (directory.updating) return directory.cancelStartup();
  try {
    await catalog({ op: "cancel" });
  } catch {
    notices.post({ key: "shelf.errors.io", error: true });
  }
}
function timestamp(time: number) {
  return new Date(time).toLocaleTimeString(locale.value, { hour: "2-digit", minute: "2-digit" });
}
</script>
<template>
  <button
    type="button"
    ref="trigger"
    class="inbox-trigger"
    :data-tip="t('tips.inbox')"
    :title="label"
    :aria-label="t('inbox.title')"
    aria-describedby="inbox-count"
    aria-haspopup="dialog"
    aria-controls="notifications"
    :aria-expanded="notices.open"
    @click="open"
  >
    <Bell aria-hidden="true" />
    <span v-if="count" aria-hidden="true" class="badge">{{ count }}</span>
    <span v-else-if="active" aria-hidden="true" class="badge dot"></span>
  </button>
  <span id="inbox-count" class="sr-only" aria-live="polite" aria-atomic="true">{{ label }}</span>
  <Teleport to="body">
    <dialog
      id="notifications"
      ref="panel"
      :aria-label="t('inbox.title')"
      @click.self="close"
      @keydown.esc.prevent="close"
      @cancel.prevent="close"
    >
      <div class="inbox-body">
        <div class="inbox-row top">
          <h2>{{ t("inbox.title") }}</h2>
          <button
            ref="closeButton"
            type="button"
            class="icon"
            :aria-label="t('close')"
            @click="close"
          >
            <X aria-hidden="true" />
          </button>
        </div>
        <div v-if="notices.open" class="inbox-scroll">
          <section v-if="active" class="tools ongoing">
            <h3>{{ t("inbox.active") }}</h3>
            <div v-if="scanning" class="panel stack">
              <div class="rowbar">
                <RefreshCw aria-hidden="true" />
                <strong v-if="directory.updating">{{
                  t(directory.stopping ? "shelf.stopping" : "shelf.updating", {
                    name: directory.updating.name,
                  })
                }}</strong>
                <strong v-else
                  >{{ t("shelf.scanning") }} · {{ scanName || t("shelf.overview") }}</strong
                >
              </div>
              <ReportDetails v-if="directory.liveScan" :report="directory.liveScan" />
              <div class="rowbar">
                <button class="quiet" type="button" :disabled="directory.stopping" @click="cancel">
                  {{ t("cancel") }}
                </button>
              </div>
            </div>
            <p v-if="directory.waiting">{{ t("shelf.queuedScans", directory.waiting) }}</p>
            <div v-if="directory.jobs.length" class="panel stack">
              <a class="rowbar" href="#settings/storage" @click="close"
                ><Download aria-hidden="true" />{{ t("transfer.title") }} ({{
                  directory.jobs.length
                }})</a
              >
              <TransferJobs />
            </div>
            <a v-if="syncing" class="panel stack" href="#settings/sync" @click="close">
              <strong class="rowbar"><Cloud aria-hidden="true" />{{ t("sync") }}</strong>
              <span v-if="cloud.running">{{ t("inbox.syncing") }}</span>
              <span v-else-if="cloud.accounts.some((a) => a.requested)">{{
                t("cloud.queued")
              }}</span>
              <span v-if="cloud.pending"
                >{{ t("cloud.pending") }} · {{ cloud.pending.toLocaleString(locale) }}</span
              >
              <span v-if="cloud.reviews"
                >{{ t("cloud.review") }} · {{ cloud.reviews.toLocaleString(locale) }}</span
              >
            </a>
          </section>
          <section v-if="notices.entries.length">
            <div class="inbox-row">
              <h3>{{ t("inbox.recent") }}</h3>
              <button type="button" class="clear" @click="remove()">{{ t("inbox.clear") }}</button>
            </div>
            <ol>
              <li v-for="entry in notices.entries" :key="entry.id">
                <component
                  :is="entry.error ? CircleAlert : CheckCircle2"
                  aria-hidden="true"
                  :class="{ issue: entry.error }"
                />
                <div class="entry">
                  <span v-if="entry.error" class="sr-only">{{ t("inbox.error") }}</span>
                  <strong
                    >{{ t(entry.key, entry.params ?? {})
                    }}<template v-if="entry.name"> · {{ entry.name }}</template></strong
                  >
                  <span v-if="entry.detailKey">{{ t(entry.detailKey) }}</span>
                  <ReportDetails v-if="entry.report" :report="entry.report" />
                  <a v-if="entry.link" :href="entry.link.href" @click="close">{{
                    t(entry.link.label)
                  }}</a>
                  <time :datetime="new Date(entry.time).toISOString()">{{
                    timestamp(entry.time)
                  }}</time>
                </div>
                <button
                  class="icon"
                  type="button"
                  :aria-label="t('inbox.dismiss')"
                  @click="remove(entry.id)"
                >
                  <X aria-hidden="true" />
                </button>
              </li>
            </ol>
          </section>
          <div v-else-if="!active" class="empty">
            <BellOff aria-hidden="true" />{{ t("inbox.empty") }}
          </div>
        </div>
      </div>
    </dialog>
  </Teleport>
</template>
<style scoped src="./notifications.css"></style>
