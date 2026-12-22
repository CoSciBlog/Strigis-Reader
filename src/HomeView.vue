<script setup lang="ts">
import {
  ArrowRight,
  BookOpen,
  ChartColumnIncreasing,
  ChevronRight,
  Heart,
  Library,
  SlidersHorizontal,
} from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { catalog, type ResumeBook, readingLink } from "./catalog";

import { useDirectory } from "./directory";

defineProps<{ recent: ResumeBook | null }>();

interface ShelfBook {
  id: string;
  library: string;
  title: string;
  progress?: number;
  status?: string;
}
const sessions = ref(0);
const shelves = ref<Record<string, ShelfBook[]>>({});
const failure = ref(false);
const directory = useDirectory();
watch(
  () => directory.completed,
  async (_, __, cleanup) => {
    let stale = false;
    cleanup(() => {
      stale = true;
    });
    if (!isTauri()) return;
    try {
      const snapshot = await catalog<{
        sessions: number;
        added: ShelfBook[];
        opened: ShelfBook[];
        favorites: ShelfBook[];
      }>({ op: "home" });
      if (stale) return;
      failure.value = false;
      sessions.value = snapshot.sessions;
      shelves.value = {
        added: snapshot.added,
        opened: snapshot.opened,
        favorites: snapshot.favorites,
      };
    } catch {
      if (!stale) failure.value = true;
    }
  },
  { immediate: true },
);

const { t, locale } = useI18n();
const sections = [
  { id: "opened", icon: BookOpen, target: "history" },
  { id: "added", icon: Library, target: "libraries" },
  { id: "favorites", icon: Heart, target: "favorites" },
  { id: "stats", icon: ChartColumnIncreasing, target: "statistics" },
];
</script>
<template>
  <section class="scenery">
    <template v-if="recent">
      <span class="eyebrow"><BookOpen aria-hidden="true" />{{ t("continue") }}</span>
      <h2><a :href="readingLink(recent)" :title="recent.title">{{ recent.title }}</a></h2>
      <div class="reading-meter">
        <progress :value="recent.progress" max="1" :aria-label="t('read.progress')"></progress>
        {{ recent.progress.toLocaleString(locale, { style: "percent" }) }}
      </div>
    </template>
    <template v-else>
      <h2>{{ t("continue") }}</h2>
      <p>{{ t("nextRead") }}</p>
    </template>
    <div class="hero-actions">
      <a class="action" :href="recent ? readingLink(recent) : '#libraries'">
        {{ recent ? t("continue") : t("jump.browse") }}<ArrowRight aria-hidden="true" />
      </a>
      <a
        class="personalize"
        href="#settings/appearance"
        :aria-label="t('personalize')"
        :title="t('personalize')"
      >
        <SlidersHorizontal aria-hidden="true" /><span>{{ t("personalize") }}</span>
      </a>
    </div>
  </section>
  <p v-if="failure" class="warning" role="alert">{{ t("shelf.errors.database") }}</p>
  <div class="shelves">
    <section class="panel" v-for="shelf in sections" :key="shelf.id">
      <h2>
        <a :href="`#${shelf.target}`" :aria-label="`${t(shelf.id)} · ${t('jump.all')}`">
          <component :is="shelf.icon" aria-hidden="true" />
          <span>{{ t(shelf.id) }}</span>
          <ChevronRight aria-hidden="true" />
        </a>
      </h2>
      <a class="destination" v-if="shelf.id === 'stats' && sessions" href="#statistics">
        <span>{{ t("journal.sessions") }}</span
        ><strong>{{ sessions.toLocaleString(locale) }}</strong>
      </a>
      <template v-else-if="shelves[shelf.id]?.length">
        <a
          class="destination"
          v-for="item in shelves[shelf.id]"
          :key="item.id"
          :href="`#libraries/${item.library}/${item.id}/read`"
        >
          <span>{{ item.title }}</span>
          <small v-if="item.progress != null">
            <progress aria-hidden="true" max="1" :value="item.progress"></progress>
            {{ item.progress.toLocaleString(locale, { style: "percent" }) }}
          </small>
        </a>
      </template>
      <p v-else>{{ t(`empty.${shelf.id}`) }}</p>
    </section>
  </div>
</template>
<style scoped>
.hero-actions,
.personalize,
.eyebrow,
.reading-meter,
.shelves h2 a,
.shelves small {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
.hero-actions {
  margin-top: calc(1.25 * var(--gap));
  flex-wrap: wrap;
  max-width: 100%;
}
.hero-actions .action {
  margin: 0;
}
.personalize {
  padding: 0.6rem 1rem;
  min-height: var(--tap);
  border-radius: var(--radius);
  border: 1px solid #ffffff80;
  background: #11173555;
  font-weight: 550;
}
.personalize:hover {
  background: #121531;
}
.scenery :where(a:focus-visible) {
  outline-color: white;
}
.scenery h2 {
  max-width: min(100%, 32rem);
}
.scenery h2 a {
  display: -webkit-box;
  overflow: hidden;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}
.scenery h2 :where(a:hover) {
  text-decoration: underline;
  text-underline-offset: 0.1em;
}
.eyebrow {
  font-weight: 600;
  letter-spacing: 0.065em;
  text-transform: uppercase;
  font-size: 0.8rem;
  margin-bottom: 0.6rem;
}
.reading-meter {
  width: min(17rem, 100%);
  margin-top: 0.8rem;
  font-variant-numeric: tabular-nums;
  font-size: 0.9rem;
  font-weight: 600;
}
progress {
  min-width: 0;
  flex: 1;
  height: 0.38rem;
  appearance: none;
  border: none;
  background: #ffffff4d;
  border-radius: 1rem;
  overflow: hidden;
}
progress::-webkit-progress-bar {
  background: transparent;
}
progress::-webkit-progress-value {
  background: currentColor;
  border-radius: 1rem;
}
.reading-meter progress {
  color: white;
}
.shelves section {
  padding: 1rem 1.2rem;
  min-width: 0;
}
.shelves h2 {
  margin: 0;
  font-size: 1.07rem;
}
.shelves h2 a {
  flex: 1;
  min-height: var(--tap);
  min-width: 0;
}
.shelves h2 a:hover {
  color: var(--primary);
}
.shelves h2 svg:first-child {
  background: var(--selected);
  padding: 0.5rem;
  border-radius: var(--radius);
  width: 2.25rem;
  height: 2.25rem;
}
.shelves h2 svg:last-child {
  width: 1rem;
  color: var(--secondary);
  margin-inline-start: auto;
}
.shelves p {
  padding: 0.6rem 0 0.4rem;
  color: var(--secondary);
  font-size: 0.92rem;
}
.shelves .destination {
  padding: 0.65rem 0.5rem;
  margin-inline: -0.5rem;
  font-size: 0.96rem;
  justify-content: space-between;
}
.shelves .destination + .destination {
  border-top: 1px solid var(--line);
  border-radius: 0;
}
.shelves small {
  flex: none;
  color: var(--primary);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.shelves progress {
  width: 3.5rem;
  flex: none;
  color: var(--primary);
  background: var(--line);
}
@container content (width < 44rem) {
  .personalize {
    width: var(--tap);
    justify-content: center;
    padding: 0;
  }
  .personalize span,
  .shelves progress {
    display: none;
  }
  .shelves section {
    padding: 0.7rem 1rem;
  }
  .shelves {
    gap: 0.8rem;
  }
}
</style>
