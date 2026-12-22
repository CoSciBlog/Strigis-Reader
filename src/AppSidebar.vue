<script setup lang="ts">
import { ChevronDown, ChevronRight, PanelLeftClose, PanelLeftOpen, X } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import mark from "../src-tauri/icons/128x128.png";
import { useDirectory } from "./directory";
import { type Page, pageOrder, pages } from "./navigation";
import { useCloud } from "./sync/cloud";

const props = defineProps<{ hash: string; page: Page; expanded: boolean; drawer?: boolean }>();
const emit = defineEmits<{ toggle: []; navigate: [] }>();
const { t } = useI18n();
const directory = useDirectory();
const cloud = useCloud();
const open = ref(props.page === "collections");
const active = computed(() =>
  props.page === "collections" ? props.hash.replace(/^#\/?/, "").split("/")[1] : undefined,
);
const failed = ref(false);
const native = isTauri();
watch(
  () => props.page,
  (page) => {
    if (page === "collections") open.value = true;
  },
);
watch(
  [open, () => props.expanded, () => cloud.running],
  async () => {
    if (!native || !open.value || !props.expanded || cloud.running) return;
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
      <template v-for="id in pageOrder" :key="id">
        <hr v-if="id === 'catalogs'">
        <span class="nav-label" v-if="expanded && (id === 'home' || id === 'catalogs')">{{
          t(id === "home" ? "jump.reading" : "jump.services")
        }}</span>
        <div v-if="id === 'settings'" class="spacer"></div>
        <template v-if="id === 'collections' && expanded && native">
          <div class="collection-nav">
            <a
              class="destination"
              href="#collections"
              :aria-current="page === id && !active ? 'page' : undefined"
              @click="emit('navigate')"
            >
              <component :is="pages[id]" aria-hidden="true" /><span>{{ t(id) }}</span>
            </a>
            <button
              type="button"
              class="nav-toggle"
              :aria-expanded="open"
              aria-controls="collection-links"
              :aria-label="t('shelf.toggleCollections')"
              :title="t('shelf.toggleCollections')"
              @click="open = !open"
            >
              <component :is="open ? ChevronDown : ChevronRight" aria-hidden="true" />
            </button>
          </div>
          <div v-show="open" id="collection-links">
            <p v-if="failed" role="alert">{{ t("shelf.errors.database") }}</p>
            <p v-else-if="!directory.collections.length">{{ t("shelf.noCollections") }}</p>
            <template v-else>
              <a
                v-for="item in directory.collections"
                :key="item.id"
                class="destination"
                :href="`#collections/${item.id}`"
                :aria-current="active === item.id ? 'page' : undefined"
                @click="emit('navigate')"
              >
                <span>{{ item.name }}<small>{{ item.libraryName }}</small></span>
                <small>{{ item.bookCount }}</small>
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
.collection-nav {
  display: flex;
  align-items: center;
  flex: none;
}
.collection-nav a {
  flex: 1;
  min-width: 0;
  gap: 0.65rem;
  padding-right: 0.2rem;
}
#collection-links {
  margin: 0 0 0.3rem 1.65rem;
  border-inline-start: 1px solid var(--line);
  padding-inline-start: 0.4rem;
}
#collection-links a {
  justify-content: space-between;
  padding: 0.45rem 0.8rem;
  gap: 0.4rem;
  border-radius: var(--radius);
}
#collection-links p,
#collection-links small {
  display: block;
  font-size: 0.8rem;
  color: var(--secondary);
}
#collection-links p {
  padding: 0.6rem;
}
</style>
