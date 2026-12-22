<script setup lang="ts">
import { BookMarked, ChevronRight, Pencil, Plus, Trash2 } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import type { Named } from "./catalog";
import { useDirectory } from "./directory";

defineProps<{ busy: boolean }>();
defineEmits<{
  manage: [action: "collection" | "renameCollection" | "deleteCollection", item?: Named];
}>();
const directory = useDirectory();
const { t } = useI18n();
</script>
<template>
  <div class="tools">
    <strong class="grow">{{ t("shelf.collectionsCount", directory.collections.length) }}</strong>
    <button
      v-if="directory.libraries.length"
      type="button"
      class="action"
      :disabled="busy"
      @click="$emit('manage', 'collection')"
    >
      <Plus aria-hidden="true" />{{ t("shelf.collection") }}
    </button>
  </div>
  <section v-if="!directory.collections.length" class="welcome panel">
    <BookMarked aria-hidden="true" />
    <h2>{{ t("shelf.noCollections") }}</h2>
    <p>{{ t(directory.libraries.length ? "shelf.collectionsIntro" : "shelf.intro") }}</p>
    <a v-if="!directory.libraries.length" class="action" href="#libraries">{{
      t("shelf.overview")
    }}</a>
  </section>
  <ul v-else class="library-overview stack">
    <li v-for="item in directory.collections" :key="item.id" class="panel tools">
      <a class="library-link grow" :href="`#collections/${item.id}`">
        <BookMarked aria-hidden="true" />
        <div>
          <h2>{{ item.name }}</h2>
          <span>{{ item.libraryName }} · {{ t("shelf.count", item.bookCount) }}</span>
        </div>
        <ChevronRight aria-hidden="true" />
      </a>
      <button
        type="button"
        class="chip"
        :disabled="busy"
        :title="t('shelf.renameCollection')"
        :aria-label="t('shelf.renameCollection')"
        @click="$emit('manage', 'renameCollection', item)"
      >
        <Pencil aria-hidden="true" />
      </button>
      <button
        type="button"
        class="chip"
        :disabled="busy"
        :title="t('shelf.deleteCollection')"
        :aria-label="t('shelf.deleteCollection')"
        @click="$emit('manage', 'deleteCollection', item)"
      >
        <Trash2 aria-hidden="true" />
      </button>
    </li>
  </ul>
</template>
