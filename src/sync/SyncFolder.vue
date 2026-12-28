<script setup lang="ts">
import { ArrowUp, Folder, FolderOpen } from "@lucide/vue";
import { computed, nextTick, ref } from "vue";
import { useI18n } from "vue-i18n";
import type { NetworkInput } from "../catalog";
import NewCloudFolder from "./NewCloudFolder.vue";

const props = defineProps<{
  browse: (path: string) => Promise<{ folders: string[] }>;
  target: (path: string) => NetworkInput | { id: string; path: string };
  disabled: boolean;
}>();
const path = defineModel<string>({ required: true });
const { t, te, locale } = useI18n();
const dialog = ref<HTMLDialogElement>();
const list = ref<HTMLElement>();
const current = ref("");
const folders = ref<string[]>([]);
const loading = ref(false);
const failure = ref("");
const parts = computed(() => current.value.split("/").filter(Boolean));
let request = 0;
async function inspect(target: string) {
  const turn = ++request;
  loading.value = true;
  failure.value = "";
  try {
    const data = await props.browse(target);
    if (turn !== request) return;
    current.value = target;
    folders.value = data.folders.sort(new Intl.Collator(locale.value, { numeric: true }).compare);
    await nextTick();
    list.value?.scrollTo(0, 0);
    list.value?.focus();
  } catch (e) {
    if (turn !== request) return;
    const key = `shelf.errors.${String(e)}`;
    failure.value = t(te(key) ? key : "shelf.errors.networkIo");
  } finally {
    if (turn === request) loading.value = false;
  }
}
function open() {
  current.value = path.value.split("/").filter(Boolean).join("/");
  folders.value = [];
  dialog.value?.showModal();
  void inspect(current.value);
}
</script>
<template>
  <div class="sync-path">
    <label
      >{{ t("cloud.directory") }}
      <input
        type="text"
        v-model.trim="path"
        maxlength="512"
        placeholder="/"
        autocapitalize="off"
        spellcheck="false"
      >
    </label>
    <button class="soft" type="button" :disabled="disabled" @click="open">
      <FolderOpen aria-hidden="true" />{{ t("net.browse") }}
    </button>
    <dialog ref="dialog" :aria-label="t('cloud.directory')" @close="request++">
      <div class="picker">
        <h3>{{ t("cloud.directory") }}</h3>
        <strong dir="auto">/{{ current }}</strong>
        <div class="actions">
          <button
            v-if="parts.length"
            class="soft"
            type="button"
            :disabled="loading"
            @click="inspect(parts.slice(0, -1).join('/'))"
          >
            <ArrowUp aria-hidden="true" />{{ t("net.up") }}
          </button>
          <NewCloudFolder
            :target="target(current)"
            :disabled="disabled || loading || !!failure"
            @created="inspect"
          />
        </div>
        <div ref="list" class="folders" tabindex="-1">
          <p v-if="loading" role="status">{{ t("net.loading") }}</p>
          <p v-else-if="failure" role="alert">{{ failure }}</p>
          <p v-else-if="!folders.length">{{ t("cloud.emptyFolder") }}</p>
          <template v-else>
            <button
              v-for="name in folders"
              :key="name"
              type="button"
              @click="inspect([...parts, name].join('/'))"
            >
              <Folder aria-hidden="true" />{{ name }}
            </button>
          </template>
        </div>
        <div class="actions">
          <button type="button" class="soft" @click="dialog?.close()">{{ t("cancel") }}</button>
          <button
            type="button"
            class="action"
            :disabled="loading || !!failure"
            @click="
              path = current;
              dialog?.close();
            "
          >
            {{ t("shelf.selectSource") }}
          </button>
        </div>
      </div>
    </dialog>
  </div>
</template>
<style scoped>
.sync-path,
.actions,
.soft,
.folders button {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}
.sync-path,
.actions {
  flex-wrap: wrap;
  align-items: end;
}
.sync-path label,
.picker {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.6rem;
}
.sync-path label {
  flex: 1 1 14rem;
  min-width: 0;
  font-weight: 600;
}
.soft,
input {
  border: 1px solid var(--line);
  padding: 0.65rem 0.85rem;
  background: var(--surface);
  color: var(--ink);
  border-radius: var(--radius);
  min-height: var(--tap);
  min-width: 0;
}
dialog {
  width: min(94%, 32rem);
}
.picker {
  overflow-wrap: anywhere;
}
.folders {
  overflow: auto;
  max-height: 40dvh;
}
.folders button,
.folders p {
  width: 100%;
  min-height: var(--tap);
  text-align: start;
  padding: 0.7rem;
  border-radius: var(--radius);
}
.folders button:focus-visible {
  outline-offset: -3px;
}
.soft:hover,
.folders button:hover {
  background: var(--selected);
}
.actions {
  justify-content: space-between;
}
</style>
