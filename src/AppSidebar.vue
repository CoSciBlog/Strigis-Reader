<script setup lang="ts">
import { PanelLeftClose, PanelLeftOpen, X } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import mark from "../src-tauri/icons/128x128.png";
import { type Page, pageOrder, pages } from "./navigation";

defineProps<{ page: Page; expanded: boolean; drawer?: boolean }>();
const emit = defineEmits<{ toggle: []; navigate: [] }>();
const { t } = useI18n();
</script>

<template>
  <nav class="sidebar" :class="{ rail: !expanded }" :aria-label="t('navigation')">
    <div class="sidebar-heading">
      <a v-if="expanded" class="brand" href="#home" @click="emit('navigate')">
        <img :src="mark" alt=""><span>{{ t("app") }}</span>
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
        <div v-if="id === 'settings'" class="spacer"></div>
        <a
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
