<script setup lang="ts">
import { ChevronDown, ChevronRight, PanelLeftClose, PanelLeftOpen, X } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, reactive, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import mark from "../src-tauri/icons/128x128.png";
import { useDirectory } from "./directory";
import { type Page, pages, sidebarPages } from "./navigation";
import { useCloud } from "./sync/cloud";

const props = defineProps<{ hash: string; page: Page; expanded: boolean; drawer?: boolean }>();
const emit = defineEmits<{ toggle: []; navigate: [] }>();
const { t } = useI18n();
const directory = useDirectory();
const cloud = useCloud();
const open = reactive({ libraries: false, collections: false });
const groups = computed(() => ({
  libraries: {
    links: "library-links",
    toggle: t("shelf.toggleLibraries"),
    empty: t("shelf.noLibraries"),
    items: directory.libraries,
  },
  collections: {
    links: "collection-links",
    toggle: t("shelf.toggleCollections"),
    empty: t("shelf.noCollections"),
    items: directory.collections,
  },
}));
const active = computed(() => props.hash.replace(/^#\/?/, "").split("/")[1]);
const failed = ref(false);
const native = isTauri();
watch(
  [() => props.page, active],
  ([page]) => {
    if (page === "libraries" || page === "collections") open[page] = true;
  },
  { immediate: true },
);
watch(
  [() => open.libraries || open.collections, () => props.expanded, () => cloud.running],
  async ([visible, expanded, syncing]) => {
    if (!native || !visible || !expanded || syncing) return;
    failed.value = false;
    try {
      await directory.refresh(true);
    } catch {
      failed.value = true;
    }
  },
  { immediate: true },
);
</script>

<template>
  <nav class="sidebar" :class="{ rail: !expanded }" :aria-label="t('navigation')">
    <div class="sidebar-heading">
      <a class="brand" href="#home" @click="emit('navigate')">
        <img :src="mark" :alt="expanded ? '' : t('app')"><span v-if="expanded">{{ t("app") }}</span>
      </a>
      <button
        type="button"
        class="nav-toggle"
        :aria-label="t(expanded ? 'collapseSidebar' : 'expandSidebar')"
        :title="t(expanded ? 'collapseSidebar' : 'expandSidebar')"
        :aria-expanded="drawer ? undefined : expanded"
        :aria-controls="drawer ? undefined : 'sidebar-links'"
        @click="emit('toggle')"
      >
        <X v-if="drawer" aria-hidden="true" />
        <PanelLeftClose v-else-if="expanded" aria-hidden="true" />
        <PanelLeftOpen v-else aria-hidden="true" />
      </button>
    </div>
    <div id="sidebar-links">
      <template v-for="id in sidebarPages" :key="id">
        <hr v-if="id === 'catalogs'">
        <span class="nav-label" v-if="expanded && (id === 'home' || id === 'catalogs')">{{
          t(id === "home" ? "jump.reading" : "jump.services")
        }}</span>
        <div v-if="id === 'settings'" class="spacer"></div>
        <template v-if="(id === 'libraries' || id === 'collections') && expanded && native">
          <div class="shelf-nav">
            <a
              class="destination"
              :href="`#${id}`"
              :aria-current="page === id && (!active || !open[id]) ? 'page' : undefined"
              @click="emit('navigate')"
            >
              <component :is="pages[id]" aria-hidden="true" /><span>{{ t(id) }}</span>
            </a>
            <button
              type="button"
              class="nav-toggle"
              :aria-expanded="open[id]"
              :aria-controls="groups[id].links"
              :aria-label="groups[id].toggle"
              :title="groups[id].toggle"
              @click="open[id] = !open[id]"
            >
              <component :is="open[id] ? ChevronDown : ChevronRight" aria-hidden="true" />
            </button>
          </div>
          <div v-show="open[id]" :id="groups[id].links" class="shelf-links">
            <p v-if="failed" role="alert">{{ t("shelf.errors.database") }}</p>
            <p v-else-if="!groups[id].items.length">{{ groups[id].empty }}</p>
            <template v-else-if="open[id]">
              <a
                v-for="item in groups[id].items"
                :key="item.id"
                class="destination"
                :href="`#${id}/${item.id}`"
                :aria-current="page === id && active === item.id ? 'page' : undefined"
                @click="emit('navigate')"
              >
                <span>
                  {{ item.name }}
                  <small v-if="'libraryName' in item">{{ item.libraryName }}</small>
                </span>
                <small aria-hidden="true">{{ item.bookCount ?? 0 }}</small>
                <span class="sr-only">{{ t("shelf.count", item.bookCount ?? 0) }}</span>
              </a>
            </template>
          </div>
        </template>
        <a
          v-else
          class="destination"
          :href="`#${id}`"
          :aria-current="page === id ? 'page' : undefined"
          :title="t(id)"
          :aria-label="t(id)"
          @click="emit('navigate')"
        >
          <component :is="pages[id]" aria-hidden="true" /><span v-if="expanded">{{ t(id) }}</span>
        </a>
      </template>
    </div>
  </nav>
</template>
<style scoped>
.shelf-nav {
  display: flex;
  align-items: center;
  flex: none;
}
.shelf-nav a {
  flex: 1;
  min-width: 0;
  gap: 0.65rem;
  padding-right: 0.2rem;
}
.shelf-links {
  margin: 0 0 0.25rem 1.2rem;
  border-inline-start: 1px solid var(--line);
  padding-inline-start: 0.4rem;
}
.shelf-links a {
  font-size: 0.84rem;
  justify-content: space-between;
  padding: 0.25rem 0.55rem;
  gap: 0.4rem;
  border-radius: var(--radius);
}
.shelf-links p,
.shelf-links small {
  display: block;
  font-size: 0.8rem;
  color: var(--secondary);
}
.shelf-links p {
  padding: 0.4rem 0.55rem;
}
</style>
