<script setup lang="ts">
import { BookmarkPlus, Highlighter, MessageSquarePlus, NotebookPen } from "@lucide/vue";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import type { Anchor } from "../reader/types";
import type { Passage } from "./anchors";
import { activity, colors, type Kind, kinds, type Mark } from "./data";

const props = defineProps<{
  book: string;
  file: string;
  marks: Mark[];
  position: Anchor;
  passage?: Passage;
  selectable: boolean;
  names: string[];
  keys: string[];
  failure: string;
}>();
const emit = defineEmits<{ refresh: []; jump: [mark: Mark] }>();
const { t, locale } = useI18n();
const draft = ref<Mark>();
const search = ref("");
const filter = ref("");
const confirm = ref("");
const failed = ref(false);
const saving = ref(false);
const visible = computed(() =>
  props.marks.filter(
    (m) =>
      (!filter.value || filter.value === m.kind) &&
      [m.title, m.body, m.quote]
        .join(" ")
        .toLocaleLowerCase(locale.value)
        .includes(search.value.trim().toLocaleLowerCase(locale.value)),
  ),
);
function add(kind: Kind) {
  const passage = kind === "highlight" || kind === "annotation" ? props.passage : undefined;
  draft.value = {
    book: props.book,
    file: props.file,
    anchor: passage?.anchor ?? props.position,
    quote: passage?.quote ?? "",
    title: "",
    body: "",
    color: "gold",
    kind,
    id: "",
    revision: 0,
  };
}
async function commit(mark: Mark, remove = false) {
  failed.value = false;
  saving.value = true;
  try {
    if (remove) await activity("remove", { id: mark.id, revision: mark.revision });
    else await activity("put", { mark });
    draft.value = undefined;
    confirm.value = "";
    search.value = "";
    filter.value = "";
    emit("refresh");
  } catch {
    failed.value = true;
  } finally {
    saving.value = false;
  }
}
</script>
<template>
  <div class="notebook">
    <p role="alert" v-if="failed || failure">{{ failed ? t("journal.error") : failure }}</p>
    <form v-if="draft" @submit.prevent="commit(draft)">
      <h3>{{ t(`journal.${draft.kind}`) }}</h3>
      <blockquote v-if="draft.quote">{{ draft.quote }}</blockquote>
      <label>{{ t("journal.title") }}<input v-model.trim="draft.title" maxlength="180"></label>
      <label
        >{{ t("journal.body")
        }}<textarea
          v-model.trim="draft.body"
          maxlength="12000"
          rows="5"
          :required="['note', 'annotation'].includes(draft.kind)"
        ></textarea></label
      >
      <label v-if="draft.quote"
        >{{ t("journal.color") }}
        <select v-model="draft.color">
          <option v-for="c in colors" :key="c" :value="c">{{ t(`journal.${c}`) }}</option>
        </select>
      </label>
      <div class="mark-actions">
        <button type="submit" :disabled="saving">{{ t("journal.save") }}</button>
        <button type="button" @click="draft = undefined">{{ t("cancel") }}</button>
      </div>
    </form>
    <template v-else>
      <div class="mark-actions">
        <button type="button" @click="add('bookmark')">
          <BookmarkPlus />{{ t("journal.bookmark") }}
        </button>
        <button type="button" @click="add('note')"><NotebookPen />{{ t("journal.note") }}</button>
        <template v-if="passage">
          <button type="button" @click="add('highlight')">
            <Highlighter />{{ t("journal.highlight") }}
          </button>
          <button type="button" @click="add('annotation')">
            <MessageSquarePlus />{{ t("journal.annotation") }}
          </button>
        </template>
      </div>
      <p v-if="selectable && !passage">{{ t("journal.select") }}</p>
      <label>{{ t("journal.search") }}<input v-model="search" type="search"></label>
      <label
        >{{ t("journal.filter") }}
        <select v-model="filter">
          <option value="">{{ t("journal.all") }}</option>
          <option v-for="k in kinds" :key="k" :value="k">{{ t(`journal.${k}`) }}</option>
        </select>
      </label>
      <p v-if="!visible.length">{{ t("journal.empty") }}</p>
      <article v-for="m in visible" :key="m.id">
        <small
          >{{ t(`journal.${m.kind}`) }} ·
          {{
            file === m.file
              ? (names[keys.indexOf(m.anchor.key)] ?? t("journal.lost"))
              : t("journal.other")
          }}</small
        >
        <strong v-if="m.title">{{ m.title }}</strong>
        <blockquote v-if="m.quote" :class="m.color">{{ m.quote }}</blockquote>
        <p v-if="m.body">{{ m.body }}</p>
        <div class="mark-actions" v-if="confirm !== m.id">
          <button type="button" @click="emit('jump', m)">{{ t("journal.jump") }}</button>
          <button type="button" @click="draft = { ...m }">{{ t("journal.edit") }}</button>
          <button type="button" @click="confirm = m.id">{{ t("journal.delete") }}</button>
        </div>
        <div class="mark-actions" v-else>
          <button type="button" :disabled="saving" @click="commit(m, true)">
            {{ t("journal.confirm") }}
          </button>
          <button type="button" @click="confirm = ''">{{ t("cancel") }}</button>
        </div>
      </article>
    </template>
  </div>
</template>
<style scoped>
.notebook,
.notebook article,
.reader-panel .notebook form {
  display: grid;
  gap: 0.75rem;
  grid-template-columns: minmax(0, 1fr);
  overflow-wrap: anywhere;
}
.notebook article {
  border-top: 1px solid var(--line);
  padding-block: var(--row);
}
.notebook blockquote,
.notebook article p {
  white-space: pre-wrap;
  max-height: 12rem;
  overflow: auto;
}
.notebook blockquote {
  margin: 0;
  border-inline-start: 0.18rem solid var(--accent);
  padding-inline-start: 0.8rem;
}
.notebook textarea {
  color: var(--ink);
  background: var(--panel);
  padding: var(--row);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  width: 100%;
  font: inherit;
}
.mark-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}
.mark-actions button {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
}
:global(.reader-stage ::highlight(gold)),
.notebook .gold {
  background: #ffdf8a;
  color: #392809;
}
:global(.reader-stage ::highlight(mint)),
.notebook .mint {
  background: #98e6c6;
  color: #0b3829;
}
:global(.reader-stage ::highlight(sky)),
.notebook .sky {
  background: #b4d9ff;
  color: #102747;
}
:global(.reader-stage ::highlight(rose)),
.notebook .rose {
  background: #ffbacc;
  color: #411127;
}
</style>
