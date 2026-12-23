<script setup lang="ts">
import { Download, Share2, X } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { computed, ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import { type Book, catalog } from "../catalog";
import { usePreferences } from "../preferences";
import type { Sample, Work } from "./data";
import { periodReport } from "./period";
import type { Summary } from "./statistics";
import { type Design, loadArtwork, renderCard } from "./statisticsCard";

const props = defineProps<{
  year: number;
  month?: number;
  records: Sample[];
  summary: Summary;
  books?: Work[];
  single?: boolean;
  libraryName?: string;
  item?: Book;
}>();
const { t, locale } = useI18n();
const prefs = usePreferences();
const dialog = ref<HTMLDialogElement>();
const card = shallowRef<ReturnType<typeof renderCard>>();
const busy = ref(false);
const loading = ref(false);
const message = ref("");
const error = ref("");
const missing = ref(false);
const themes: Design[] = ["violet", "forest", "sunset"];
const design = ref<Design>("violet");
const range = ref<"all" | "year" | "month">("all");
const monthLabel = computed(() =>
  new Date(props.year, props.month ?? 0, 1).toLocaleDateString(locale.value, {
    year: "numeric",
    month: "long",
  }),
);
let ticket = 0;
let artwork: Promise<HTMLImageElement | undefined> | undefined;
async function preview() {
  const current = ++ticket;
  card.value = undefined;
  message.value = error.value = "";
  missing.value = false;
  loading.value = true;
  try {
    let summary = props.summary;
    if (range.value !== "all") {
      const report = periodReport(
        props.records,
        props.books ?? [],
        new Date(),
        props.year,
        range.value === "month" ? props.month : undefined,
      );
      summary = { ...report.summary, completed: report.completed };
    }
    if (!summary.total) {
      message.value = "journal.noPeriod";
      return;
    }
    let book = props.item;
    const target = props.books?.[0];
    if (props.single && !book) {
      if (!target) throw Error("book");
      book = await catalog<Book>({ op: "readTarget", library: target.library, book: target.id });
      if (!book || book.id !== target.id) throw Error("book");
    }
    if (current !== ticket) return;
    if (book) artwork ??= loadArtwork(book).catch(() => undefined);
    const cover = await artwork;
    if (current !== ticket) return;
    missing.value = !!book && !cover;
    const period =
      range.value === "all"
        ? t("journal.lifetime")
        : range.value === "year"
          ? String(props.year)
          : monthLabel.value;
    card.value = renderCard({
      width: prefs.cardWidth,
      design: design.value,
      summary,
      period,
      book,
      scope: props.libraryName,
      cover,
      t,
      locale: locale.value,
    });
  } catch {
    if (current === ticket) error.value = "card.previewError";
  } finally {
    if (current === ticket) loading.value = false;
  }
}
function open() {
  range.value = props.month == null ? "all" : "month";
  dialog.value?.showModal();
  void preview();
}
function reset() {
  ticket++;
  card.value = undefined;
  artwork = undefined;
}
async function send(share: boolean) {
  if (!card.value || busy.value) return;
  busy.value = true;
  message.value = error.value = "";
  try {
    const success = await invoke<boolean>("export_statistics_image", {
      content: card.value.image.split(",")[1],
      share,
    });
    message.value = success ? (share ? "card.opened" : "journal.exported") : "journal.cancelled";
  } catch {
    error.value = share ? "card.shareError" : "card.saveError";
  } finally {
    busy.value = false;
  }
}
</script>
<template>
  <div>
    <button type="button" class="chip" @click="open">
      <Share2 aria-hidden="true" />{{ t("card.title") }}
    </button>
    <Teleport to="body">
      <dialog
        ref="dialog"
        class="statistics-card"
        :aria-label="t('card.title')"
        @close="reset"
        @cancel="busy && $event.preventDefault()"
      >
        <div class="stack">
          <div class="tools">
            <strong>{{ t("card.title") }}</strong>
            <button
              type="button"
              class="chip"
              :aria-label="t('close')"
              :disabled="busy"
              @click="dialog?.close()"
            >
              <X aria-hidden="true" />
            </button>
          </div>
          <label class="tools">
            {{ t("card.period") }}
            <select v-model="range" :disabled="busy" @change="preview">
              <option value="all">{{ t("journal.lifetime") }}</option>
              <option value="year">{{ year }}</option>
              <option v-if="month != null" value="month">{{ monthLabel }}</option>
            </select>
          </label>
          <label class="tools"
            >{{ t("insights.design") }}
            <select v-model="design" :disabled="busy" @change="preview">
              <option v-for="d in themes" :key="d" :value="d">{{ t(`insights.${d}`) }}</option>
            </select>
          </label>
          <span v-if="loading" role="status">{{ t("card.preparing") }}</span>
          <img v-if="card" :src="card.image" :alt="card.alt">
          <small v-if="missing">{{ t("card.noCover") }}</small>
          <small v-if="card">JPG · {{ prefs.cardWidth }} × {{ prefs.cardWidth * 1.25 }} px</small>
          <p v-if="error" role="alert">{{ t(error) }}</p>
          <p v-if="message" role="status">{{ t(message) }}</p>
          <div class="tools actions">
            <button class="chip" type="button" :disabled="!card || busy" @click="send(false)">
              <Download aria-hidden="true" />{{ t("card.save") }}
            </button>
            <button class="action" type="button" :disabled="!card || busy" @click="send(true)">
              <Share2 aria-hidden="true" />{{ t("card.share") }}
            </button>
          </div>
        </div>
      </dialog>
    </Teleport>
  </div>
</template>
<style scoped>
.statistics-card {
  max-height: 92dvh;
  overflow-wrap: anywhere;
}
.tools {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
}
select {
  max-width: 100%;
}
img {
  display: block;
  width: min(100%, 40dvh);
  margin: auto;
  border-radius: 0.75rem;
  border: 1px solid var(--line);
}
small {
  text-align: center;
  color: var(--secondary);
}
.actions button {
  flex: 1 1 auto;
}
</style>
