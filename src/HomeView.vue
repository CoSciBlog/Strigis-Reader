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
import { useI18n } from "vue-i18n";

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
  <div class="shelves">
    <section v-for="shelf in sections" :key="shelf.id">
      <h2><component :is="shelf.icon" aria-hidden="true" />{{ t(shelf.id) }}</h2>
      <div class="empty panel">
        <component :is="shelf.empty" aria-hidden="true" />{{ t(`empty.${shelf.id}`) }}
      </div>
    </section>
  </div>
</template>
