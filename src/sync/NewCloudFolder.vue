<script setup lang="ts">
import { FolderPlus } from "@lucide/vue";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import type { NetworkInput } from "../catalog";
import { bridge } from "./cloud";

const props = defineProps<{
  target: NetworkInput | { id: string; path: string };
  disabled: boolean;
}>();
const emit = defineEmits<{ created: [path: string] }>();
const { t, te } = useI18n();
const dialog = ref<HTMLDialogElement>();
const input = ref<HTMLInputElement>();
const draft = ref("");
const saving = ref(false);
const failure = ref("");
const name = computed(() => draft.value.trim());
const child = computed(() => [props.target.path, name.value].filter(Boolean).join("/"));
const invalid = computed(
  () =>
    !name.value ||
    [".", ".."].includes(name.value) ||
    /[/\\?#]/u.test(name.value) ||
    /\p{Cc}/u.test(name.value) ||
    new TextEncoder().encode(child.value).length > 512,
);
function open() {
  draft.value = "";
  failure.value = "";
  dialog.value?.showModal();
  input.value?.focus();
}
async function create() {
  if (saving.value || props.disabled || invalid.value) return;
  saving.value = true;
  failure.value = "";
  try {
    await bridge("createFolder", { target: props.target, name: name.value });
    dialog.value?.close();
    emit("created", child.value);
  } catch (e) {
    const key = e === "busy" ? "cloud.result.busy" : `shelf.errors.${String(e)}`;
    failure.value = t(te(key) ? key : "shelf.errors.folderCreate");
  } finally {
    saving.value = false;
  }
}
</script>
<template>
  <button type="button" class="folder-action" :disabled="disabled" @click="open">
    <FolderPlus aria-hidden="true" />{{ t("cloud.newFolder") }}
  </button>
  <Teleport to="body">
    <dialog
      ref="dialog"
      :aria-label="t('cloud.newFolder')"
      @cancel="saving && $event.preventDefault()"
    >
      <form class="new-folder" @submit.prevent.stop="create">
        <h3>{{ t("cloud.newFolder") }}</h3>
        <strong dir="auto">/{{ target.path }}</strong>
        <label
          >{{ t("cloud.folderName") }}
          <input
            ref="input"
            v-model="draft"
            maxlength="512"
            :disabled="saving"
            required
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            @input="failure = ''"
          >
        </label>
        <p>{{ t("cloud.createHint") }}</p>
        <p role="alert" v-if="draft && invalid">{{ t("shelf.errors.folderName") }}</p>
        <p role="alert" v-else-if="failure">{{ failure }}</p>
        <div>
          <button type="button" class="folder-action" :disabled="saving" @click="dialog?.close()">
            {{ t("cancel") }}
          </button>
          <button type="submit" class="action" :disabled="disabled || saving || invalid">
            {{ t(saving ? "cloud.creatingFolder" : "cloud.createFolder") }}
          </button>
        </div>
      </form>
    </dialog>
  </Teleport>
</template>
<style scoped>
.new-folder,
.new-folder label {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.6rem;
  overflow-wrap: anywhere;
}
.new-folder div,
.folder-action {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.new-folder div {
  justify-content: space-between;
}
.folder-action,
.new-folder input {
  border: 1px solid var(--line);
  background: var(--surface);
  color: var(--ink);
  border-radius: var(--radius);
  min-width: 0;
  padding: 0.5rem 0.7rem;
  min-height: var(--tap);
}
.folder-action:hover {
  background: var(--selected);
}
</style>
