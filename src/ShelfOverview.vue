<script
  setup
  lang="ts"
  generic="
    T extends Named & {
      bookCount?: number;
      libraryName?: string;
      label?: string;
      catalogs?: Named[];
    },
  "
>
import { BookMarked, ChevronRight, LibraryBig, Plus } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import ActionMenu, { type MenuAction } from "./ActionMenu.vue";
import type { Named } from "./catalog";

const props = defineProps<{
  area: "libraries" | "collections";
  items: T[];
  busy: boolean;
  needsLibrary?: boolean;
  actions: (item: T) => MenuAction[];
}>();
defineEmits<{ create: [] }>();
const { t } = useI18n();
const libraries = computed(() => props.area === "libraries");
const icon = computed(() => (libraries.value ? LibraryBig : BookMarked));
const entries = computed(() =>
  props.items.map((item) => ({
    item,
    label: item.label ?? item.name,
    summary: [
      t("shelf.count", item.bookCount ?? 0),
      item.libraryName,
      item.catalogs?.length ? t("feeds.count", item.catalogs.length) : "",
    ]
      .filter(Boolean)
      .join(" · "),
  })),
);
</script>
<template>
  <div class="tools overview-heading">
    <strong class="grow">{{
      t(libraries ? "shelf.librariesCount" : "shelf.collectionsCount", items.length)
    }}</strong>
    <div v-if="!needsLibrary" class="tools">
      <button
        type="button"
        class="action"
        :disabled="!libraries && busy"
        :data-tip="t(libraries ? 'tips.library' : 'tips.collection')"
        @click="$emit('create')"
      >
        <Plus aria-hidden="true" />{{ t(libraries ? "shelf.create" : "shelf.collection") }}
      </button>
      <slot name="actions" />
    </div>
  </div>
  <section v-if="!items.length" class="welcome panel">
    <component :is="icon" aria-hidden="true" />
    <h2>{{ t(libraries ? "shelf.welcome" : "shelf.noCollections") }}</h2>
    <p>{{ t(libraries || needsLibrary ? "shelf.intro" : "shelf.collectionsIntro") }}</p>
    <a v-if="needsLibrary" class="action" href="#libraries">{{ t("shelf.overview") }}</a>
  </section>
  <ul v-else class="library-overview stack">
    <li v-for="{ item, label, summary } in entries" :key="item.id" class="panel tools">
      <a
        class="library-link grow"
        :href="`#${area}/${item.id}`"
        :aria-label="label"
        :aria-description="summary"
      >
        <component :is="icon" aria-hidden="true" />
        <div>
          <h2>{{ item.name }}</h2>
          <span>{{ summary }}</span>
        </div>
        <ChevronRight aria-hidden="true" />
      </a>
      <ActionMenu :name="label" :busy="busy" :actions="actions(item)" />
    </li>
  </ul>
</template>
