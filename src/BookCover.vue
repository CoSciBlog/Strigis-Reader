<script setup lang="ts">
import { BookOpen } from "@lucide/vue";
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { type Book, catalog, networkState } from "./catalog";
import { observeCover } from "./networkCover";

const props = defineProps<{ book: Book }>();
const { t } = useI18n();
const image = ref<string | null>();
const failed = ref(false);
const jacket = ref<HTMLElement>();
watch(
  [jacket, () => props.book, () => props.book.cover, () => props.book.preferred],
  async ([element, book], _, cleanup) => {
    if (!element) return;
    image.value = null;
    failed.value = false;
    const file = book.files.find((f) => f.id === book.preferred);
    if (!book.cover) {
      if (file && networkState(file) === "remote") {
        cleanup(
          observeCover(element, book.id, file.id, (value) => {
            image.value = value;
          }),
        );
      }
      return;
    }
    let stale = false;
    cleanup(() => {
      stale = true;
    });
    try {
      const result = await catalog<string | null>({ op: "image", id: book.cover });
      if (!stale) image.value = result;
    } catch {
      if (!stale) failed.value = true;
    }
  },
);
</script>
<template>
  <span ref="jacket" class="jacket" :data-tone="book.id.charCodeAt(0) % 5">
    <img v-if="image" :src="image" alt="" loading="lazy">
    <template v-else>
      <BookOpen aria-hidden="true" />
      <strong>{{ book.title }}</strong>
      <small>{{ failed ? t("shelf.errors.image") : book.author }}</small>
    </template>
  </span>
</template>
