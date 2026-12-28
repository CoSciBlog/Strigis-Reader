<script setup lang="ts">
import { BookOpen, ChartColumnIncreasing, ChevronRight, Heart, Library } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { activity, type Metrics } from "./activity/data";
import MetricGrid from "./activity/MetricGrid.vue";
import { summarize } from "./activity/statistics";
import BookCover from "./BookCover.vue";
import BookMenu from "./BookMenu.vue";
import { catalog, type ShelfBook } from "./catalog";
import { useDirectory } from "./directory";
import { useHomeActions } from "./homeActions";
import MembershipDialog from "./MembershipDialog.vue";
import { useNotifications } from "./notifications";

const emit = defineEmits<{ refreshRecent: [] }>();
const revision = ref(0);
const { busy, membership, problem, inspect, mark, favorite, choose, assign } = useHomeActions(
  () => {
    revision.value++;
    emit("refreshRecent");
  },
);
const metrics = shallowRef<Metrics>();
const summary = computed(() => summarize(metrics.value?.sessions ?? [], []));
const metricsError = ref(false);
const shelves = shallowRef<Record<string, ShelfBook[]>>({});
const notices = useNotifications();
const directory = useDirectory();
watch(
  [() => directory.completed, revision, () => directory.lastReport?.downloadTotal],
  async (_, __, cleanup) => {
    let stale = false;
    cleanup(() => {
      stale = true;
    });
    if (!isTauri()) return;
    try {
      const snapshot = await catalog<{
        added: ShelfBook[];
        opened: ShelfBook[];
        favorites: ShelfBook[];
      }>({ op: "home" });
      if (stale) return;

      shelves.value = {
        added: snapshot.added,
        opened: snapshot.opened,
        favorites: snapshot.favorites,
      };
      try {
        const result = await activity("metrics", {});
        if (!stale) {
          metrics.value = result;
          metricsError.value = false;
        }
      } catch {
        if (!stale) metricsError.value = true;
      }
    } catch {
      if (!stale) notices.post({ key: "shelf.errors.database", error: true });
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
  <div class="shelves">
    <section :class="shelf.id" v-for="shelf in sections" :key="shelf.id">
      <h2>
        <a :href="`#${shelf.target}`" :aria-label="`${t(shelf.id)} · ${t('jump.all')}`">
          <component :is="shelf.icon" aria-hidden="true" />
          <span>{{ t(shelf.id) }}</span>
          <ChevronRight aria-hidden="true" />
        </a>
      </h2>
      <p v-if="shelf.id === 'stats' && metricsError" role="alert">{{ t("journal.error") }}</p>
      <MetricGrid
        v-else-if="shelf.id === 'stats' && metrics && (metrics.inventory || summary.total)"
        :summary="summary"
        :inventory="metrics.inventory"
        :completed="metrics.completed"
        compact
      />
      <div v-else-if="shelves[shelf.id]?.length" class="home-books">
        <div class="home-book" v-for="item in shelves[shelf.id]" :key="item.id">
          <a
            class="destination"
            :title="item.title"
            :href="`#libraries/${item.library}/${item.id}/read`"
          >
            <BookCover :book="item" class="home-cover" aria-hidden="true" />
            <span class="book-text">
              <span>{{ item.title }}</span>
              <small v-if="item.progress != null">
                <progress aria-hidden="true" max="1" :value="item.progress"></progress>
                {{ item.progress.toLocaleString(locale, { style: "percent" }) }}
              </small>
            </span>
          </a>
          <BookMenu
            :book="item"
            :library="item.library"
            :busy="busy"
            @info="inspect(item)"
            @mark="mark"
            @favorite="favorite"
            @assign="choose(item.library, $event)"
          />
        </div>
      </div>
      <p v-else>{{ t(`empty.${shelf.id}`) }}</p>
    </section>
  </div>
  <div v-if="membership" class="catalog">
    <MembershipDialog
      :target="{ book: membership.book }"
      :library="membership.library"
      :collections="membership.library.collections ?? []"
      :busy="busy"
      :problem="problem"
      @close="membership = undefined"
      @add="assign"
    />
  </div>
</template>
<style scoped>
.shelves {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1.4rem clamp(1.5rem, 3vw, 3rem);
  max-width: 72rem;
}
.shelves section {
  min-width: 0;
  border-top: 1px solid var(--line);
  padding-top: 0.5rem;
}
.shelves h2 {
  margin: 0 0 0.4rem;
  font-size: 1.03rem;
}
.shelves h2 a,
.shelves small {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.shelves h2 a {
  min-height: var(--tap);
}
.shelves h2 svg {
  color: var(--primary);
  width: 1.2em;
  height: 1.2em;
}
.shelves h2 svg:last-child {
  width: 1rem;
  color: var(--secondary);
  margin-inline-start: auto;
}
.shelves p {
  color: var(--secondary);
  font-size: 0.9rem;
  padding-bottom: 0.6rem;
}
.shelves .destination {
  padding: 0.35rem 0;
  gap: 0.65rem;
  font-size: 0.9rem;
  font-weight: 600;
  justify-content: space-between;
}
.shelves a:hover {
  background: none;
  color: var(--primary);
}
.home-books {
  display: grid;
  min-width: 0;
}
:is(.opened, .added) .home-books {
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: var(--gap);
}
:is(.opened, .added) .destination {
  display: grid;
  align-content: start;
  grid-template-columns: minmax(0, 1fr);
  font-size: 0.86rem;
  min-width: 0;
}
.home-book {
  position: relative;
  min-width: 0;
}
:is(.opened, .added) .home-book :deep(.action-menu) {
  position: absolute;
  top: 0.35rem;
  right: 0;
}
.home-book :deep(.action-menu > .chip) {
  display: grid;
  place-items: center;
  width: var(--tap);
  height: var(--tap);
  border-radius: var(--radius);
}
.favorites .home-book {
  display: flex;
  align-items: center;
}
.favorites .destination {
  min-width: 0;
  flex: 1;
}
.favorites .home-book :deep(.chip:is(:hover, [aria-expanded="true"])) {
  background: var(--selected);
}
.shelves .home-cover {
  width: 100%;
  padding: 0;
}
.favorites .home-cover {
  width: 2rem;
}
.book-text {
  grid-template-columns: minmax(0, 1fr);
  min-width: 0;
  flex: 1;
  display: grid;
  gap: 0.25rem;
}
.book-text > span {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.shelves small {
  min-width: 0;
  order: -1;
  color: var(--primary);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.shelves progress {
  width: 0;
  min-width: 0;
  flex: 1;
  height: 0.22rem;
  appearance: none;
  border: none;
  color: var(--primary);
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
@container content (width < 46rem) {
  .shelves {
    grid-template-columns: 1fr;
    gap: 1rem;
  }
  :is(.opened, .added) .home-books {
    grid-template-columns: none;
    grid-auto-flow: column;
    grid-auto-columns: min(7rem, max(5.5rem, 29%));
    justify-content: start;
    overflow-x: auto;
    overscroll-behavior-inline: contain;
    scroll-snap-type: x proximity;
    scrollbar-width: thin;
    padding: 0.45rem;
    margin: -0.45rem;
    scroll-padding-inline: 0.45rem;
    gap: 0.75rem;
  }
  .home-book {
    scroll-snap-align: start;
  }
}
</style>
