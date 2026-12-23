<script setup lang="ts">
import { BookOpen } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { type Book, catalog, networkState, type ShelfBook } from "./catalog";
import { observeCover } from "./networkCover";

const props = defineProps<{ book: Book | ShelfBook; artworkOnly?: boolean }>();
const remoteFile = computed(() => {
  const book = props.book;
  if (book.cover) return null;
  if (!("files" in book)) return book.remoteFile;
  const file = book.files.find((f) => f.id === book.preferred);
  return file && networkState(file) === "remote" ? file.id : null;
});
const { t } = useI18n();
const image = ref<string | null>();
const failed = ref(false);
const jacket = ref<HTMLElement>();
function imageError() {
  image.value = null;
  failed.value = true;
}
watch(
  [jacket, () => props.book, () => props.book.cover, remoteFile],
  async ([element, book, cover, file], _, cleanup) => {
    if (!element) return;
    image.value = null;
    failed.value = false;
    if (!cover) {
      if (file) {
        cleanup(
          observeCover(element, book.id, file, (value) => {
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
      const result = await catalog<string | null>({ op: "image", id: cover });
      if (!stale) image.value = result;
    } catch {
      if (!stale) failed.value = true;
    }
  },
);
</script>
<template>
  <span ref="jacket" class="jacket" :data-tone="book.id.charCodeAt(0) % 5">
    <img v-if="image" :src="image" alt="" loading="lazy" @error="imageError">
    <template v-else-if="!artworkOnly">
      <BookOpen aria-hidden="true" />
      <template v-if="'author' in book">
        <strong>{{ book.title }}</strong>
        <small>{{ failed ? t("shelf.errors.image") : book.author }}</small>
      </template>
    </template>
  </span>
</template>
