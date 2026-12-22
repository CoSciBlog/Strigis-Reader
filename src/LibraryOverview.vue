<script setup lang="ts">
import {
  ChevronRight,
  Files,
  FolderPlus,
  LibraryBig,
  Pencil,
  Plus,
  RefreshCw,
  Settings2,
  Trash2,
} from "@lucide/vue";
import { useI18n } from "vue-i18n";
import type { Action, Library, Progress } from "./catalog";
import NetworkFolders from "./NetworkFolders.vue";

const props = defineProps<{
  libraries: Library[];
  busy: boolean;
  problem: string;
  progress?: Progress;
  submit: (action: Action) => Promise<void>;
}>();
defineEmits<{
  manage: [action: "create" | "rename" | "remove", library?: Library];
  clear: [];
}>();
const { t } = useI18n();
const settings = ["recursive", "copy", "evictFinished"] as const;
function configure(library: Library, field: (typeof settings)[number], event: Event) {
  void props.submit({
    op: "configure",
    library: library.id,
    recursive: !!library.recursive,
    copy: !!library.copy,
    evictFinished: !!library.evictFinished,
    [field]: (event.target as HTMLInputElement).checked,
  });
}
</script>
<template>
  <div class="tools">
    <strong class="grow">{{ t("shelf.librariesCount", libraries.length) }}</strong>
    <button type="button" class="action" :disabled="busy" @click="$emit('manage', 'create')">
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
        <button
          type="button"
          class="chip"
          :disabled="busy"
          :title="t('shelf.rename')"
          :aria-label="t('shelf.rename')"
          @click="$emit('manage', 'rename', item)"
        >
          <Pencil aria-hidden="true" />
        </button>
        <button
          type="button"
          class="chip"
          :disabled="busy"
          :title="t('shelf.remove')"
          :aria-label="t('shelf.remove')"
          @click="$emit('manage', 'remove', item)"
        >
          <Trash2 aria-hidden="true" />
        </button>
      </div>
      <div class="tools sources">
        <button
          type="button"
          class="chip"
          :disabled="busy"
          @click="submit({ op: 'scan', library: item.id, mode: 'files' })"
        >
          <Files aria-hidden="true" />{{ t("shelf.files") }}
        </button>
        <button
          type="button"
          class="chip"
          :disabled="busy"
          @click="submit({ op: 'scan', library: item.id, mode: 'folder' })"
        >
          <FolderPlus aria-hidden="true" />{{ t("shelf.folderAdd") }}
        </button>
        <NetworkFolders
          :library="item"
          :busy="busy"
          :progress="progress"
          :problem="problem"
          :submit="submit"
          @clear="$emit('clear')"
        />
        <button
          type="button"
          class="chip"
          :disabled="busy"
          :title="t('shelf.refresh')"
          :aria-label="t('shelf.refresh')"
          @click="submit({ op: 'scan', library: item.id, mode: 'refresh' })"
        >
          <RefreshCw />
        </button>
      </div>
      <details class="config">
        <summary><Settings2 aria-hidden="true" />{{ t("shelf.config") }}</summary>
        <div class="stack">
          <label v-for="field in settings" :key="field">
            <input
              type="checkbox"
              :checked="!!item[field]"
              :disabled="busy"
              @change="configure(item, field, $event)"
            >
            {{ t(`shelf.${field}`) }}
          </label>
        </div>
        <p>{{ t("shelf.copyHint") }}</p>
        <p>{{ t("shelf.cacheHint") }}</p>
      </details>
    </li>
  </ul>
</template>
<style scoped>
.library-overview {
  list-style: none;
  padding: 0;
  margin: 0;
}
.library-overview > li {
  padding: var(--gap);
  gap: 0.6rem;
}
.library-link {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding-block: 0.35rem;
  border-radius: var(--radius);
}
.library-link > div {
  min-width: 0;
}
.library-link span {
  color: var(--secondary);
  font-size: 0.9rem;
}
.library-link > svg {
  color: var(--primary);
}
.library-link > svg:first-child {
  width: 3rem;
  height: 3rem;
  padding: 0.7rem;
  border-radius: var(--radius);
  background: var(--selected);
}
.library-link:hover h2 {
  text-decoration: underline;
}
.sources {
  border-top: 1px solid var(--line);
  padding-top: 0.85rem;
}
.config .stack {
  gap: 0.4rem;
  margin-block: 0.4rem;
}
@container content (width < 34rem) {
  .library-link > svg:first-child {
    display: none;
  }
  .library-link {
    gap: 0.25rem;
  }
}
</style>
