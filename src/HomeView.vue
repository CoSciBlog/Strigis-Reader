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
import { onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { catalog } from "./catalog";

interface ShelfBook {
  id: string;
  library: string;
  title: string;
}
const shelves = ref<Record<string, ShelfBook[]>>({});
const failure = ref(false);
onMounted(async () => {
  if (!isTauri()) return;
  try {
    shelves.value = await catalog<Record<string, ShelfBook[]>>({ op: "home" });
  } catch {
    failure.value = true;
  }
});

const { t } = useI18n();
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
    <p>{{ t("nextRead") }}</p>
    <a class="action" href="#settings/appearance"
      ><SlidersHorizontal aria-hidden="true" />{{ t("personalize") }}</a
    >
  </section>
  <p v-if="failure" class="warning" role="alert">{{ t("shelf.errors.database") }}</p>
  <div class="shelves">
    <section v-for="shelf in sections" :key="shelf.id">
      <h2><component :is="shelf.icon" aria-hidden="true" />{{ t(shelf.id) }}</h2>
      <div v-if="shelves[shelf.id]?.length" class="panel">
        <a
          class="destination"
          v-for="item in shelves[shelf.id]"
          :key="item.id"
          :href="`#libraries/${item.library}/${item.id}`"
          >{{
            item.title
          }}</a
        >
      </div>
      <div v-else class="empty panel">
        <component :is="shelf.empty" aria-hidden="true" />{{ t(`empty.${shelf.id}`) }}
      </div>
    </section>
  </div>
</template>
