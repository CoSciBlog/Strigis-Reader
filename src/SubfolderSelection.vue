<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, shallowRef, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import {
  catalog,
  type InitialSource,
  type Library,
  type LibraryPreview,
  type LibrarySelection,
} from "./catalog";

const props = defineProps<{ source: InitialSource; libraries: Library[]; busy: boolean }>();
const emit = defineEmits<{ selection: [selection?: LibrarySelection]; error: [error: unknown] }>();
const { t, te, locale } = useI18n();
const preview = shallowRef<LibraryPreview>();
const prefix = ref(false);
const excluded = ref(new Set<string>());
const problem = ref("");
let active = true;

const names = computed(() => new Set(props.libraries.map((l) => l.name)));
const rows = computed(() => {
  const parent = prefix.value ? preview.value?.parent : "";
  return (preview.value?.folders ?? []).map((folder) => {
    const name = (parent ? `${parent} - ${folder}` : folder).trim();
    return { folder, name, taken: names.value.has(name) };
  });
});
const available = computed(() => rows.value.filter((row) => !row.taken));
const selected = computed(() => available.value.filter((row) => !excluded.value.has(row.folder)));
watchEffect(() => {
  const ticket = preview.value?.ticket;
  emit(
    "selection",
    ticket
      ? { ticket, prefix: prefix.value, folders: selected.value.map((row) => row.folder) }
      : undefined,
  );
});

function toggle(folder: string) {
  if (!excluded.value.delete(folder)) excluded.value.add(folder);
}
function toggleAll() {
  excluded.value =
    selected.value.length === available.value.length
      ? new Set(rows.value.map((row) => row.folder))
      : new Set();
}
function discard(ticket: string) {
  catalog({ op: "discardPreview", ticket }).catch((e) => emit("error", e));
}
async function load() {
  problem.value = "";
  try {
    const result = await catalog<LibraryPreview>({ op: "previewLibraries", source: props.source });
    if (!active) return discard(result.ticket);
    result.folders.sort(new Intl.Collator(locale.value, { numeric: true }).compare);
    preview.value = result;
  } catch (e) {
    const key = `shelf.errors.${String(e)}`;
    problem.value = t(te(key) ? key : "shelf.errors.io");
  }
}
onMounted(load);
onUnmounted(() => {
  active = false;
  if (preview.value) discard(preview.value.ticket);
});
</script>
<template>
  <div v-if="problem">
    <p class="warning" role="alert">{{ problem }}</p>
    <button class="chip" type="button" @click="load">{{ t("shelf.tryAgain") }}</button>
  </div>
  <p v-else-if="!preview" role="status">{{ t("shelf.loadingFolders") }}</p>
  <p v-else-if="!rows.length" role="status">{{ t("shelf.noSubfolders") }}</p>
  <template v-else>
    <p>{{ t("shelf.splitHint") }}</p>
    <label v-if="preview.parent">
      <input type="checkbox" v-model="prefix" :disabled="busy">
      {{ t("shelf.prefixParent", { parent: preview.parent }) }}
    </label>
    <div class="folder-selection">
      <label class="select-all">
        <input
          type="checkbox"
          :checked="!!selected.length && selected.length === available.length"
          :indeterminate="!!selected.length && selected.length !== available.length"
          :disabled="busy || !available.length"
          @change="toggleAll"
        >
        {{ t("shelf.allFolders") }}
        <span>{{ selected.length }} / {{ rows.length }}</span>
      </label>
      <div class="child-folders">
        <label v-for="row in rows" :key="row.folder" :class="{ taken: row.taken }">
          <input
            type="checkbox"
            :checked="!row.taken && !excluded.has(row.folder)"
            :disabled="busy || row.taken"
            @change="toggle(row.folder)"
          >
          {{ row.name }}
          <span v-if="row.taken">{{ t("shelf.nameTaken") }}</span>
        </label>
      </div>
    </div>
  </template>
</template>
<style scoped>
label {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  min-height: var(--tap);
  cursor: pointer;
}
input {
  flex: none;
  margin: 0;
}
p:not(.warning),
span,
.taken {
  font-size: 0.9rem;
  color: var(--secondary);
}
span {
  margin-inline-start: auto;
  flex: none;
}
.folder-selection {
  border: 1px solid var(--line);
  border-radius: var(--radius);
  overflow: hidden;
}
.folder-selection label {
  padding: 0.25rem 0.7rem;
}
.select-all {
  font-weight: 600;
  border-bottom: 1px solid var(--line);
}
.child-folders {
  max-height: clamp(7rem, 90dvh - 30rem, 17rem);
  overflow-y: auto;
}
label.taken {
  cursor: default;
}
.child-folders label:not(.taken):is(:hover, :focus-within) {
  background: var(--selected);
}
</style>
