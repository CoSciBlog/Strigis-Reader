<script setup lang="ts">
import { BookOpen, ChartColumnIncreasing, ChevronRight, Heart, Library } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import BookCover from "./BookCover.vue";
import { catalog, type ShelfBook } from "./catalog";
import { useDirectory } from "./directory";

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
          <BookCover
            v-if="shelf.id === 'opened' || shelf.id === 'added'"
            :book="item"
            class="home-cover"
            aria-hidden="true"
          />
          <span class="book-text">
            <span>{{ item.title }}</span>
            <small v-if="item.progress != null">
              <progress aria-hidden="true" max="1" :value="item.progress"></progress>
              {{ item.progress.toLocaleString(locale, { style: "percent" }) }}
            </small>
          </span>
        </a>
      </template>
      <p v-else>{{ t(`empty.${shelf.id}`) }}</p>
    </section>
  </div>
</template>
<style scoped>
.shelves h2 a,
.shelves small {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
progress {
  min-width: 0;
  flex: 1;
  height: 0.38rem;
  appearance: none;
  border: none;
  background: var(--line);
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
.shelves .home-cover {
  width: 3.5rem;
  padding: 0;
  border-radius: 0.18rem 0.4rem 0.4rem 0.18rem;
  box-shadow: var(--lift);
}
.book-text {
  min-width: 0;
  flex: 1;
  display: grid;
  gap: 0.35rem;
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
  max-width: 7rem;
  color: var(--primary);
}
@container content (width < 44rem) {
  .shelves section {
    padding: 0.7rem 1rem;
  }
  .shelves {
    gap: 0.8rem;
  }
}
</style>
