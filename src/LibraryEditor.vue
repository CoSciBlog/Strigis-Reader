<script setup lang="ts">
import { Cloud, Folder, Radio, Settings2, X } from "@lucide/vue";
import { computed, onMounted, onUnmounted, ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import CatalogPicker from "./CatalogPicker.vue";
import {
  catalog,
  type InitialSource,
  type Library,
  type LibrarySelection,
  type Named,
  type NetworkInput,
  type OfflineState,
} from "./catalog";
import { useDirectory } from "./directory";
import NetworkFolders from "./NetworkFolders.vue";
import SubfolderSelection from "./SubfolderSelection.vue";

const props = defineProps<{ library?: Library; libraries: Library[]; systemSmb: boolean }>();
const emit = defineEmits<{
  close: [];
  saved: [scanId?: string | string[]];
  error: [error: unknown];
}>();
const { t, te } = useI18n();
const dialog = ref<HTMLDialogElement>();
const network = ref<InstanceType<typeof NetworkFolders>>();
const name = ref(props.library?.name ?? "");
const options = ref({
  refreshOnStart: props.library?.refreshOnStart !== 0,
  recursive: !!props.library?.recursive,
  folderView: !!props.library?.folderView,
  copy: !!props.library?.copy,
  evictFinished: !!props.library?.evictFinished,
});
const directory = useDirectory();
const rootPins = ref<Record<string, boolean>>({});
function pinned(id: string) {
  return directory.offline?.pins.some((pin) => pin.source === id && !pin.folder) ?? false;
}
function togglePin(id: string, checked: boolean) {
  if (checked === pinned(id)) delete rootPins.value[id];
  else rootPins.value[id] = checked;
}
const source = shallowRef<InitialSource>();
const folderLabel = ref("");
const busy = ref(false);
const problem = ref("");
const split = ref(false);
const selection = shallowRef<LibrarySelection>();
const canSave = computed(
  () => !busy.value && (split.value ? !!selection.value?.folders.length : !!name.value.trim()),
);
const title = computed(() =>
  props.library ? "shelf.editLibrary" : split.value ? "shelf.splitTitle" : "shelf.create",
);

function setSplit(enabled: boolean) {
  problem.value = "";
  selection.value = undefined;
  split.value = enabled;
}

function failure(e: unknown) {
  const key = `shelf.errors.${String(e)}`;
  problem.value = t(te(key) ? key : "shelf.errors.io");
}
const picking = ref(false);
const feeds = ref<Named[]>([]);
function chooseCatalogs(items: Named[]) {
  feeds.value = items;
  if (!name.value.trim() && items.length === 1 && items[0])
    name.value = items[0].name.slice(0, 100);
}
function clearSource() {
  feeds.value = [];
  if (source.value?.kind === "folder") {
    catalog({ op: "discardFolder", ticket: source.value.ticket }).catch((e) => emit("error", e));
  }
  source.value = undefined;
  setSplit(false);
}
async function pickFolder() {
  busy.value = true;
  problem.value = "";
  try {
    const folder = await catalog<{ ticket: string; label: string } | null>({ op: "pickFolder" });
    if (!folder) return;
    source.value = { kind: "folder", ticket: folder.ticket };
    folderLabel.value = folder.label || t("shelf.localFolder");
  } catch (e) {
    failure(e);
  } finally {
    busy.value = false;
  }
}
function selectNetwork(label: string, config: NetworkInput, batch: boolean) {
  setSplit(batch);
  source.value = { kind: "network", name: label, config };
}
async function save() {
  if (!canSave.value) return;
  busy.value = true;
  problem.value = "";
  try {
    let scanId: string | string[] | undefined;
    if (props.library) {
      const state = await catalog<OfflineState | null>({
        op: "configure",
        rootPins: rootPins.value,
        library: props.library.id,
        name: name.value,
        ...options.value,
      });
      if (state) await directory.applyPins(state, Object.values(rootPins.value).includes(true));
    } else if (split.value && selection.value) {
      scanId = await catalog<string[]>({ op: "createLibraries", ...selection.value });
      source.value = undefined;
    } else if (feeds.value.length) {
      await catalog({
        op: "createWithSource",
        name: name.value,
        source: { kind: "opds", catalogs: feeds.value.map((f) => f.id) },
      });
    } else if (source.value) {
      scanId = await catalog<string>({
        op: "createWithSource",
        name: name.value,
        source: source.value,
      });
      source.value = undefined;
    } else {
      await catalog({ op: "create", name: name.value });
    }
    dialog.value?.close();
    emit("saved", scanId);
  } catch (e) {
    failure(e);
  } finally {
    busy.value = false;
  }
}
onMounted(() => {
  dialog.value?.showModal();
  // Transfers normally load after startup scans. Settings can open before then.
  if (props.library?.network?.length && !directory.offline) {
    void directory.inspectOffline().catch(failure);
  }
});
onUnmounted(clearSource);
</script>
<template>
  <dialog
    ref="dialog"
    class="shelf-editor library-editor"
    :aria-label="t(title)"
    @cancel="busy && $event.preventDefault()"
    @close="emit('close')"
  >
    <form class="stack" @submit.prevent="save">
      <h2>{{ t(title) }}</h2>
      <label v-if="!split" class="stack"
        >{{ t("shelf.name") }}
        <input type="text" v-model="name" required maxlength="100" :disabled="busy">
      </label>
      <section v-if="library" class="library-options stack">
        <h3><Settings2 aria-hidden="true" />{{ t("shelf.config") }}</h3>
        <div v-for="(_, key) in options" :key="key">
          <label :data-tip="t(`tips.libraryOptions.${key}`)"
            ><input type="checkbox" v-model="options[key]" :disabled="busy">
            {{ t(`shelf.${key}`) }}
          </label>
          <p v-if="key === 'copy' || key === 'evictFinished'">
            {{ t(key === "copy" ? "shelf.copyHint" : "shelf.cacheHint") }}
          </p>
        </div>
        <div v-if="library.network?.length">
          <label v-for="item in library.network" :key="item.id" :data-tip="t('transfer.pinHint')">
            <input
              type="checkbox"
              :checked="rootPins[item.id] ?? pinned(item.id)"
              :disabled="busy || !directory.offline"
              @change="togglePin(item.id, ($event.target as HTMLInputElement).checked)"
            >
            {{ t("transfer.pin")
            }}<span v-if="library.network.length > 1" dir="auto">{{ item.name }}</span>
          </label>
          <p>{{ t("transfer.pinHint") }}</p>
        </div>
      </section>
      <section v-else class="stack">
        <span v-if="!split">{{ t("shelf.sourceLabel") }}</span>
        <div v-if="feeds.length" class="tools choice">
          <button type="button" class="chip grow" :disabled="busy" @click="picking = true">
            <Radio aria-hidden="true" />{{ feeds.map((f) => f.name).join(", ") }}
          </button>
          <button
            type="button"
            class="chip"
            :disabled="busy"
            :aria-label="t('shelf.clearSource')"
            @click="clearSource"
          >
            <X aria-hidden="true" />
          </button>
        </div>
        <template v-else-if="!source">
          <button type="button" class="chip" :disabled="busy" @click="pickFolder">
            <Folder aria-hidden="true" />{{ t("shelf.chooseFolder") }}
          </button>
          <button type="button" class="chip" :disabled="busy" @click="network?.open()">
            <Cloud aria-hidden="true" />{{ t("shelf.addNetwork") }}
          </button>
          <button type="button" class="chip" :disabled="busy" @click="picking = true">
            <Radio aria-hidden="true" />{{ t("feeds.asSource") }}
          </button>
        </template>
        <div v-else class="panel tools choice">
          <Folder v-if="source.kind === 'folder'" aria-hidden="true" />
          <Cloud v-else aria-hidden="true" />
          <strong class="grow">{{ source.kind === "folder" ? folderLabel : source.name }}</strong>
          <button
            type="button"
            class="chip"
            :aria-label="t('shelf.clearSource')"
            :title="t('shelf.clearSource')"
            :disabled="busy"
            @click="clearSource"
          >
            <X />
          </button>
        </div>
        <p
          v-if="
            !split &&
            systemSmb &&
            source?.kind === 'network' &&
            'provider' in source.config &&
            source.config.provider === 'smb'
          "
        >
          {{ t("shelf.smbOnCreate") }}
        </p>
        <label v-if="source" class="split-option">
          <input type="checkbox" :checked="split" :disabled="busy" @change="setSplit(!split)">
          {{ t("shelf.splitFolders") }}
        </label>
        <SubfolderSelection
          v-if="source && split"
          :source="source"
          :libraries="libraries"
          :busy="busy"
          @selection="
            selection = $event;
            problem = '';
          "
          @error="emit('error', $event)"
        />
      </section>
      <p v-if="problem" role="alert" class="warning">{{ problem }}</p>
      <div class="tools editor-actions">
        <button type="button" class="chip" :disabled="busy" @click="dialog?.close()">
          {{ t("cancel") }}
        </button>
        <button type="submit" class="action" :disabled="!canSave">
          {{
            split
              ? t("shelf.createCount", selection?.folders.length ?? 0)
              : t(
                  library
                    ? "shelf.save"
                    : busy && source
                      ? "shelf.creating"
                      : "shelf.createLibrary",
                )
          }}
        </button>
      </div>
    </form>
  </dialog>
  <CatalogPicker
    v-if="picking"
    :selected="feeds"
    @close="picking = false"
    @select="chooseCatalogs"
  />
  <NetworkFolders
    v-if="!library"
    ref="network"
    :busy="busy"
    :draft-name="name.trim()"
    :system-smb="systemSmb"
    @select="selectNetwork"
  />
</template>
<style scoped>
section.stack {
  gap: 0.5rem;
}
.split-option,
.library-editor h3,
.library-options label {
  display: flex;
  gap: 0.55rem;
  align-items: center;
}
.library-options label {
  align-items: flex-start;
}
.split-option input,
.library-options input {
  flex: none;
  margin: 0.2rem 0 0;
}
.library-editor p:not(.warning) {
  font-size: 0.9rem;
  color: var(--secondary);
}
.library-editor .library-options p {
  margin: 0.25rem 0 0 1.7rem;
}
.library-editor section > .chip {
  justify-content: flex-start;
  flex-wrap: nowrap;
  text-align: left;
}
section svg {
  color: var(--primary);
}
.choice {
  padding: 0.5rem;
}
</style>
