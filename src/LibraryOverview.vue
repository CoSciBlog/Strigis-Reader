<script setup lang="ts">
import { Cloud, Files, FolderPlus, Pencil, RefreshCw, Trash2 } from "@lucide/vue";
import { computed, nextTick, ref } from "vue";
import type { Action, Library, Progress, ScanMode } from "./catalog";
import LibraryEditor from "./LibraryEditor.vue";
import NetworkFolders from "./NetworkFolders.vue";
import { android } from "./reader/device";
import ShelfOverview from "./ShelfOverview.vue";

const props = defineProps<{
  libraries: Library[];
  busy: boolean;
  problem: string;
  progress?: Progress;
  submit: (action: Action) => Promise<void>;
}>();
const emit = defineEmits<{
  remove: [library: Library];
  saved: [scanId?: string | string[]];
  clear: [];
  error: [error: unknown];
}>();
const editor = ref<{ library?: Library }>();
const network = ref<InstanceType<typeof NetworkFolders>>();
const networkId = ref<string>();
const target = computed(() => props.libraries.find((lib) => lib.id === networkId.value));
function actions(library: Library) {
  const scan = (mode: ScanMode) => props.submit({ op: "scan", library: library.id, mode });
  return [
    {
      icon: Pencil,
      label: "shelf.editLibrary",
      run: () => {
        editor.value = { library };
      },
    },
    {
      icon: RefreshCw,
      label: "shelf.rescan",
      description: "shelf.rescanHint",
      run: () => scan("rescan"),
    },
    { icon: Files, label: "shelf.files", divider: true, run: () => scan("files") },
    { icon: FolderPlus, label: "shelf.folderAdd", run: () => scan("folder") },
    {
      icon: Cloud,
      label: "net.title",
      count: library.network?.length,
      run: () => showNetwork(library.id),
    },
    { icon: Trash2, label: "shelf.remove", divider: true, run: () => emit("remove", library) },
  ];
}
async function showNetwork(id: string) {
  networkId.value = id;
  await nextTick();
  network.value?.open();
}
</script>
<template>
  <ShelfOverview
    area="libraries"
    :items="libraries"
    :busy="busy"
    :actions="actions"
    @create="editor = {}"
  />
  <LibraryEditor
    v-if="editor"
    :library="editor.library"
    :libraries="libraries"
    :system-smb="libraries[0]?.systemSmb ?? android"
    @close="editor = undefined"
    @saved="emit('saved', $event)"
    @error="emit('error', $event)"
  />
  <NetworkFolders
    v-if="target"
    ref="network"
    :library="target"
    :busy="busy"
    :progress="progress"
    :problem="problem"
    :submit="submit"
    @clear="emit('clear')"
  />
</template>
