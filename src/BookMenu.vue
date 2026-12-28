<script setup lang="ts">
import { BookCheck, BookOpen, Check, Download, Heart, HeartOff, Info, Plus } from "@lucide/vue";
import { computed, shallowRef } from "vue";
import ActionMenu, { type MenuAction } from "./ActionMenu.vue";
import { type Book, catalog, networkState, type ShelfBook } from "./catalog";
import { useDirectory } from "./directory";
import { useNotifications } from "./notifications";

const props = defineProps<{ book: Book | ShelfBook; library: string; busy: boolean }>();
const emit = defineEmits<{
  info: [book: Book];
  mark: [book: Book, status: "finished" | "unread"];
  assign: [book: Book];
  favorite: [book: Book];
}>();
const directory = useDirectory();
const notices = useNotifications();
const loaded = shallowRef<Book>();

// Home has only previews. Resolve one current record on demand, even when
// the same title also appears in another row.
async function prepare() {
  try {
    const item = await catalog<Book | null>({
      op: "readTarget",
      library: props.library,
      book: props.book.id,
    });
    if (item) {
      loaded.value = item;
      return true;
    }
    notices.post({ key: "shelf.errors.missing", error: true });
  } catch {
    notices.post({ key: "shelf.errors.database", error: true });
  }
  return false;
}
const actions = computed<MenuAction[]>(() => {
  const item = "files" in props.book ? props.book : loaded.value;
  if (!item) return [];
  const disabled = props.busy;
  const file = item.files.find((f) => f.id === item.preferred);
  const state = file && networkState(file);
  return [
    { icon: Info, label: "shelf.bookInfo", run: () => emit("info", item) },
    ...(state
      ? [
          {
            icon: state === "cached" ? Check : Download,
            label: state === "cached" ? "shelf.cached" : "shelf.downloadBook",
            disabled: state === "cached" || directory.pending(item.preferred),
            run: () => directory.enqueueBook(props.library, item),
          },
        ]
      : []),
    {
      icon: BookCheck,
      label: "shelf.markRead",
      disabled,
      run: () => emit("mark", item, "finished"),
    },
    {
      icon: BookOpen,
      label: "shelf.markUnread",
      disabled,
      run: () => emit("mark", item, "unread"),
    },
    {
      icon: Plus,
      label: "shelf.assign",
      disabled,
      divider: true,
      run: () => emit("assign", item),
    },
    {
      icon: item.favorite ? HeartOff : Heart,
      label: item.favorite ? "shelf.unstar" : "shelf.star",
      disabled,
      run: () => emit("favorite", item),
    },
  ];
});
</script>
<template>
  <ActionMenu
    :name="book.title"
    :actions="actions"
    :prepare="'files' in book ? undefined : prepare"
    :floating="!('files' in book)"
  />
</template>
