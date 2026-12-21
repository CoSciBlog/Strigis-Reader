<script setup lang="ts">
import {
  BookHeart,
  BookOpen,
  BookOpenText,
  ChartColumnIncreasing,
  Heart,
  Library,
  SlidersHorizontal,
} from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { catalog } from "./catalog";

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
onMounted(async () => {
  if (!isTauri()) return;
  try {
    const snapshot = await catalog<{
      sessions: number;
      added: ShelfBook[];
      opened: ShelfBook[];
      favorites: ShelfBook[];
    }>({ op: "home" });
    sessions.value = snapshot.sessions;
    shelves.value = {
      added: snapshot.added,
      opened: snapshot.opened,
      favorites: snapshot.favorites,
    };
  } catch {
    failure.value = true;
  }
});

const { t, locale } = useI18n();
const recent = computed(() =>
  shelves.value.opened?.find(
    (item) => !item.status || ["reading", "rereading"].includes(item.status),
  ),
);
const sections = [
  { id: "opened", icon: BookOpen, empty: BookOpenText },
  { id: "added", icon: Library, empty: Library },
  { id: "favorites", icon: Heart, empty: BookHeart },
  { id: "stats", icon: ChartColumnIncreasing, empty: ChartColumnIncreasing },
];
</script>
<template>
  <section class="scenery">
    <h2>{{ t("continue") }}</h2>
    <p v-if="recent">
      <a :href="`#libraries/${recent.library}/${recent.id}/read`"
        ><strong>{{ recent.title }}</strong> ·
        {{ recent.progress?.toLocaleString(locale, { style: "percent" }) }}</a
      >
    </p>
    <p v-else>{{ t("nextRead") }}</p>
    <a class="action" href="#settings/appearance"
      ><SlidersHorizontal aria-hidden="true" />{{ t("personalize") }}</a
    >
  </section>
  <p v-if="failure" class="warning" role="alert">{{ t("shelf.errors.database") }}</p>
  <div class="shelves">
    <section v-for="shelf in sections" :key="shelf.id">
      <h2><component :is="shelf.icon" aria-hidden="true" />{{ t(shelf.id) }}</h2>
      <a class="destination panel" v-if="shelf.id === 'stats' && sessions" href="#statistics"
        >{{ t("journal.sessions") }} · {{ sessions.toLocaleString(locale) }}</a
      >
      <div v-else-if="shelves[shelf.id]?.length" class="panel">
        <a
          class="destination"
          v-for="item in shelves[shelf.id]"
          :key="item.id"
          :href="`#libraries/${item.library}/${item.id}`"
          >{{ item.title }}
          <small v-if="item.progress !== undefined">{{
            item.progress.toLocaleString(locale, { style: "percent" })
          }}</small></a
        >
      </div>
      <div v-else class="empty panel">
        <component :is="shelf.empty" aria-hidden="true" />{{ t(`empty.${shelf.id}`) }}
      </div>
    </section>
  </div>
</template>
