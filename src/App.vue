<script setup lang="ts">
import { CalendarDays, Menu, X } from "@lucide/vue";
import { computed, onErrorCaptured, onMounted, onUnmounted, ref, watch, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import mark from "../src-tauri/icons/128x128.png";
import About from "./AboutView.vue";
import { initialize, signal } from "./diagnostics/monitor";
import CatalogView from "./tools/CatalogView.vue";
import "./tools/panels.css";
import Dashboard from "./activity/ReadingDashboard.vue";
import { dateLabel } from "./format";
import Home from "./HomeView.vue";
import LibraryView from "./LibraryView.vue";
import { pageOrder, pages, tabs, useRoute } from "./navigation";
import Planned from "./PlannedFeature.vue";
import { resolveLanguage, usePreferences } from "./preferences";
import Settings from "./SettingsView.vue";
import { useCloud } from "./sync/cloud";
import SyncView from "./sync/SyncView.vue";
import { useTheme } from "./theme";

const { t, locale } = useI18n();
const prefs = usePreferences();
const route = useRoute();
const cloud = useCloud();
const resume = () => {
  if (!document.hidden) void cloud.trigger("resume");
};
const online = () => void cloud.trigger("online");
let schedule: number;
const exception = () => signal("exception");
const rejection = () => signal("rejection");
onErrorCaptured(() => {
  exception();
});
onMounted(() => {
  void initialize();
  window.addEventListener("error", exception);
  window.addEventListener("unhandledrejection", rejection);
  void cloud.trigger("startup");
  document.addEventListener("visibilitychange", resume);
  window.addEventListener("online", online);
  schedule = window.setInterval(() => void cloud.trigger("interval"), 60000);
});
onUnmounted(() => {
  clearInterval(schedule);
  window.removeEventListener("error", exception);
  window.removeEventListener("unhandledrejection", rejection);
  document.removeEventListener("visibilitychange", resume);
  window.removeEventListener("online", online);
});
const systemLocale = ref(navigator.language);
const changed = () => {
  systemLocale.value = navigator.language;
};
window.addEventListener("languagechange", changed);
const now = ref(new Date());
const timer = window.setInterval(() => {
  now.value = new Date();
}, 30000);
onUnmounted(() => {
  window.clearInterval(timer);
  window.removeEventListener("languagechange", changed);
});
const date = computed(() =>
  dateLabel(now.value, prefs.settings.language === "auto" ? systemLocale.value : locale.value),
);
const menu = ref<HTMLDialogElement>();
const main = ref<HTMLElement>();
useTheme();
watchEffect(() => {
  locale.value = resolveLanguage(prefs.settings.language, systemLocale.value);
  document.documentElement.lang = locale.value;
  document.title = t("app");
});
watch(
  route,
  () => {
    menu.value?.close();
    signal("route");
    main.value?.focus({ preventScroll: true });
    window.scrollTo(0, 0);
  },
  { flush: "post" },
);
</script>

<template>
  <a href="#content" class="skip" @click.prevent="main?.focus()">{{ t("skip") }}</a>
  <nav class="sidebar" :aria-label="t('navigation')">
    <a class="brand" href="#home" :aria-label="t('app')">
      <img :src="mark" alt=""><span>{{ t("app") }}</span>
    </a>
    <template v-for="id in pageOrder" :key="id">
      <hr v-if="id === 'catalogs'">
      <div v-if="id === 'settings'" class="spacer"></div>
      <a
        class="destination"
        :href="`#${id}`"
        :aria-current="route.page === id ? 'page' : undefined"
        :title="t(id)"
        :aria-label="t(id)"
      >
        <component :is="pages[id]" aria-hidden="true" /><span>{{ t(id) }}</span>
      </a>
    </template>
  </nav>
  <main id="content" tabindex="-1" ref="main">
    <div class="content">
      <header>
        <h1>{{ t(route.page) }}</h1>
        <span v-if="route.page === 'home'" class="today"
          ><CalendarDays aria-hidden="true" />{{ date }}</span
        >
      </header>
      <p class="warning" v-if="prefs.issue" role="alert">{{ t(prefs.issue) }}</p>
      <a class="destination" v-if="cloud.reviews && route.page !== 'sync'" href="#sync"
        >{{ t("cloud.review") }} · {{ cloud.reviews.toLocaleString(locale) }}</a
      >
      <Home v-if="route.page === 'home'" />
      <SyncView v-else-if="route.page === 'sync'" />
      <CatalogView v-else-if="route.page === 'catalogs'" />
      <Dashboard
        v-else-if="route.page === 'history' || route.page === 'statistics'"
        :key="route.page"
        :history="route.page === 'history'"
      />
      <LibraryView
        v-else-if="['libraries', 'favorites', 'collections'].includes(route.page)"
        :key="route.page"
        :area="route.page"
      />
      <Settings v-else-if="route.page === 'settings'" :category="route.category" />
      <About v-else-if="route.page === 'about'" />
      <Planned v-else :area="route.page" :icon="pages[route.page]" />
    </div>
  </main>
  <nav class="bottom" :aria-label="t('navigation')">
    <a
      v-for="id in tabs"
      :key="id"
      :href="`#${id}`"
      :aria-current="route.page === id ? 'page' : undefined"
      :aria-label="t(id)"
    >
      <component :is="pages[id]" aria-hidden="true" /><span>{{ t(id) }}</span>
    </a>
    <button
      type="button"
      aria-haspopup="dialog"
      :aria-label="t('more')"
      @click="menu?.showModal()"
      :class="{ active: !tabs.some((id) => id === route.page) }"
    >
      <Menu aria-hidden="true" /><span>{{ t("more") }}</span>
    </button>
  </nav>
  <dialog ref="menu" :aria-label="t('navigation')" class="sheet">
    <div class="sheet-title">
      <strong>{{ t("navigation") }}</strong>
      <button type="button" :aria-label="t('close')" @click="menu?.close()">
        <X aria-hidden="true" />
      </button>
    </div>
    <a
      v-for="id in pageOrder"
      :key="id"
      class="destination"
      :href="`#${id}`"
      :aria-current="route.page === id ? 'page' : undefined"
      @click="menu?.close()"
    >
      <component :is="pages[id]" aria-hidden="true" />{{ t(id) }}
    </a>
  </dialog>
</template>
