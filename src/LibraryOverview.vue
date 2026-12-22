<script setup lang="ts">
import { ChevronRight, LibraryBig, Plus } from "@lucide/vue";
import { computed, nextTick, ref } from "vue";
import { useI18n } from "vue-i18n";
import type { Action, Library, Progress } from "./catalog";
import LibraryActions from "./LibraryActions.vue";
import LibraryEditor from "./LibraryEditor.vue";
import NetworkFolders from "./NetworkFolders.vue";
import { android } from "./reader/device";

const props = defineProps<{
  libraries: Library[];
  busy: boolean;
  problem: string;
  progress?: Progress;
  submit: (action: Action) => Promise<void>;
}>();
const emit = defineEmits<{
  remove: [library: Library];
  saved: [scanId?: string];
  clear: [];
  error: [error: unknown];
}>();
const { t } = useI18n();
const editor = ref<{ library?: Library }>();
const network = ref<InstanceType<typeof NetworkFolders>>();
const networkId = ref<string>();
const target = computed(() => props.libraries.find((lib) => lib.id === networkId.value));
async function showNetwork(id: string) {
  networkId.value = id;
  await nextTick();
  network.value?.open();
}
</script>
<template>
  <div class="tools">
    <strong class="grow">{{ t("shelf.librariesCount", libraries.length) }}</strong>
    <button type="button" class="action" :disabled="busy" @click="editor = {}">
      <Plus aria-hidden="true" />{{ t("shelf.create") }}
    </button>
  </div>
  <section v-if="!libraries.length" class="welcome panel">
    <LibraryBig aria-hidden="true" />
    <h2>{{ t("shelf.welcome") }}</h2>
    <p>{{ t("shelf.intro") }}</p>
  </section>
  <ul v-else class="library-overview stack">
    <li v-for="item in libraries" :key="item.id" class="panel stack">
      <div class="tools">
        <a class="library-link grow" :href="`#libraries/${item.id}`" :aria-label="item.name">
          <LibraryBig aria-hidden="true" />
          <div>
            <h2>{{ item.name }}</h2>
            <span>{{ t("shelf.count", item.bookCount ?? 0) }}</span>
          </div>
          <ChevronRight aria-hidden="true" />
        </a>
        <LibraryActions
          :library="item"
          :busy="busy"
          @edit="editor = { library: item }"
          @remove="emit('remove', item)"
          @network="showNetwork(item.id)"
          @scan="submit({ op: 'scan', library: item.id, mode: $event })"
        />
      </div>
    </li>
  </ul>
  <LibraryEditor
    v-if="editor"
    :library="editor.library"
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
