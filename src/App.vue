<script setup lang="ts">
import { CalendarDays, Menu } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, onErrorCaptured, onMounted, onUnmounted, ref, watch, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import AppSidebar from "./AppSidebar.vue";
import { initialize, signal } from "./diagnostics/monitor";
import "./tools/panels.css";
import "./library.css";
import { catalog, type ResumeBook, readingLink } from "./catalog";
import { useDirectory } from "./directory";
import { dateLabel } from "./format";
import Home from "./HomeView.vue";
import { lazyView } from "./lazyView";
import { pages, tabs, useNavigationLayout, useRoute } from "./navigation";
import Planned from "./PlannedFeature.vue";
import { resolveLanguage, usePreferences } from "./preferences";
import ResumeButton from "./ResumeButton.vue";
import { useCloud } from "./sync/cloud";
import { useTheme } from "./theme";

const About = lazyView(() => import("./AboutView.vue"));
const CatalogView = lazyView(() => import("./tools/CatalogView.vue"));
const Dashboard = lazyView(() => import("./activity/ReadingDashboard.vue"));
const LibraryView = lazyView(() => import("./LibraryView.vue"));
const Settings = lazyView(() => import("./SettingsView.vue"));

const { t, locale } = useI18n();
const prefs = usePreferences();
const route = useRoute();
const linkedCatalog = computed(() => {
  const match = /^#\/?libraries\/([^/]+)\/opds\/([^/]+)$/.exec(route.value.hash);
  return match?.[1] && match[2] ? { library: match[1], feed: match[2] } : undefined;
});
const cloud = useCloud();
const directory = useDirectory();
const recent = ref<ResumeBook | null>(null);
const reopen = ref(0);
let lookup = 0;
async function refreshRecent() {
  if (!isTauri()) return;
  const ticket = ++lookup;
  try {
    const book = await catalog<ResumeBook | null>({ op: "resume" });
    if (ticket === lookup) recent.value = book;
  } catch {
    // The catalog logs the native error. Never offer an outdated reading target.
    if (ticket === lookup) recent.value = null;
  }
}
function continueReading() {
  if (!recent.value) return;
  const link = readingLink(recent.value);
  // The reader can close while its deep link is still in the address bar.
  if (link === location.hash) reopen.value++;
  else location.hash = link;
}
watch(
  [route, () => cloud.running, () => directory.completed],
  () => {
    if (!cloud.running) void refreshRecent();
  },
  { immediate: true },
);
const resume = () => {
  if (!document.hidden) {
    void refreshRecent();
    void cloud.trigger("resume");
  } else void cloud.trigger("background");
};
const online = () => void cloud.trigger("online");
const shutdown = () => void cloud.shutdown();
const pageHide = () => {
  if (!document.hidden) void cloud.trigger("background");
};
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
  if (isTauri()) void directory.startup();
  document.addEventListener("visibilitychange", resume);
  window.addEventListener("online", online);
  window.addEventListener("strigis-close", shutdown);
  window.addEventListener("pagehide", pageHide);
});
onUnmounted(() => {
  window.removeEventListener("strigis-close", shutdown);
  window.removeEventListener("pagehide", pageHide);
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
const layout = useNavigationLayout();
function toggleSidebar() {
  const size = layout.value;
  if (size !== "phone") prefs.sidebar[size] = !prefs.sidebar[size];
}
const menu = ref<HTMLDialogElement>();
const menuOpen = ref(false);
function openMenu() {
  menu.value?.showModal();
  menuOpen.value = true;
}
watch(layout, () => {
  menu.value?.close();
  menuOpen.value = false;
});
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
    signal(route.value.page);
    main.value?.focus({ preventScroll: true });
    window.scrollTo(0, 0);
  },
  { flush: "post" },
);
</script>

<template>
  <a href="#content" class="skip" @click.prevent="main?.focus()">{{ t("skip") }}</a>
  <AppSidebar
    v-if="layout !== 'phone'"
    :page="route.page"
    :hash="route.hash"
    :expanded="prefs.sidebar[layout]"
    @toggle="toggleSidebar"
  />
  <dialog
    v-else
    id="mobile-sidebar"
    ref="menu"
    class="nav-drawer"
    :aria-label="t('navigation')"
    @click.self="menu?.close()"
    @keydown.esc.prevent="menu?.close()"
    @close="menuOpen = false"
  >
    <AppSidebar
      :page="route.page"
      :hash="route.hash"
      expanded
      drawer
      @toggle="menu?.close()"
      @navigate="menu?.close()"
    />
  </dialog>
  <main id="content" tabindex="-1" ref="main">
    <div class="content">
      <header>
        <div class="page-title">
          <button
            v-if="layout === 'phone'"
            type="button"
            class="nav-toggle"
            aria-haspopup="dialog"
            aria-controls="mobile-sidebar"
            :aria-expanded="menuOpen"
            :aria-label="t('expandSidebar')"
            @click="openMenu"
          >
            <Menu aria-hidden="true" />
          </button>
          <h1>{{ t(route.page) }}</h1>
        </div>
        <span v-if="route.page === 'home'" class="today">
          <CalendarDays aria-hidden="true" />{{ date }}
        </span>
      </header>
      <p class="warning" v-if="prefs.issue" role="alert">{{ t(prefs.issue) }}</p>
      <a class="destination" v-if="cloud.reviews && route.category !== 'sync'" href="#settings/sync"
        >{{ t("cloud.review") }} · {{ cloud.reviews.toLocaleString(locale) }}</a
      >
      <div v-if="directory.updating" class="refresh-notice panel" role="status">
        <span>{{
          t(directory.stopping ? "shelf.stopping" : "shelf.updating", {
            name: directory.updating.name,
          })
        }}</span>
        <button
          type="button"
          class="chip"
          :disabled="directory.stopping"
          @click="directory.cancelStartup"
        >
          {{ t("cancel") }}
        </button>
      </div>
      <div v-if="directory.failures.length" class="refresh-notice panel" role="status">
        <span>{{ t("shelf.incomplete") }} {{ directory.failures.filter(Boolean).join(", ") }}</span>
        <button type="button" class="chip" @click="directory.failures = []">
          {{ t("close") }}
        </button>
      </div>
      <Home v-if="route.page === 'home'" />
      <CatalogView
        v-else-if="route.page === 'catalogs' || linkedCatalog"
        :key="route.hash"
        :source="linkedCatalog"
      />
      <Dashboard
        v-else-if="route.page === 'history' || route.page === 'statistics'"
        :key="route.page"
        :history="route.page === 'history'"
        @cleared="refreshRecent"
      />
      <LibraryView
        v-else-if="['libraries', 'favorites', 'collections'].includes(route.page)"
        :key="route.hash + reopen"
        :area="route.page"
        @refresh-recent="refreshRecent"
      />
      <Settings v-else-if="route.page === 'settings'" :category="route.category" />
      <About v-else-if="route.page === 'about'" />
      <Planned v-else :area="route.page" :icon="pages[route.page]" />
    </div>
  </main>
  <div class="app-actions">
    <ResumeButton
      v-if="recent && route.page !== 'settings'"
      :book="recent"
      @click="continueReading"
    />
    <nav v-if="layout === 'phone'" class="bottom" :aria-label="t('navigation')">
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
        aria-controls="mobile-sidebar"
        :aria-expanded="menuOpen"
        @click="openMenu"
        :class="{ active: !tabs.some((id) => id === route.page) }"
      >
        <Menu aria-hidden="true" /><span>{{ t("more") }}</span>
      </button>
    </nav>
  </div>
</template>

<style scoped>
.refresh-notice {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 1rem;
  flex-wrap: wrap;
  margin-bottom: 1rem;
}
.refresh-notice span {
  flex: 1 1 12rem;
  overflow-wrap: anywhere;
}
</style>
