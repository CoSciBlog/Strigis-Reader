<script setup lang="ts">
import { BookOpen } from "@lucide/vue";
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { type Book, catalog } from "./catalog";

const props = defineProps<{ book: Book }>();
const { t } = useI18n();
const image = ref<string | null>();
const failed = ref(false);
watch(
  () => props.book.cover,
  async (id) => {
    image.value = null;
    failed.value = false;
    if (!id) return;
    try {
      const result = await catalog<string | null>({ op: "image", id });
      if (id === props.book.cover) image.value = result;
    } catch {
      failed.value = true;
    }
  },
  { immediate: true },
);
</script>
<template>
  <span class="jacket" :data-tone="book.id.charCodeAt(0) % 5">
    <img v-if="image" :src="image" alt="" loading="lazy">
    <template v-else>
      <BookOpen aria-hidden="true" />
      <strong>{{ book.title }}</strong>
      <small>{{ failed ? t("shelf.errors.image") : book.author }}</small>
    </template>
  </span>
</template>
