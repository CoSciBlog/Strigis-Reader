<script setup lang="ts">
import { Pencil, Plus, Trash2 } from "@lucide/vue";
import type { Named } from "./catalog";
import { useDirectory } from "./directory";
import ShelfOverview from "./ShelfOverview.vue";

defineProps<{ busy: boolean }>();
const directory = useDirectory();
type Entry = (typeof directory.collections)[number];
const emit = defineEmits<{
  manage: [action: "collection" | "editCollection" | "deleteCollection", item?: Named];
  add: [collection: Entry];
}>();
function actions(item: Entry) {
  return [
    {
      icon: Pencil,
      label: "shelf.editCollection",
      run: () => emit("manage", "editCollection", item),
    },
    { icon: Plus, label: "shelf.addBooks", run: () => emit("add", item) },
    {
      icon: Trash2,
      label: "shelf.deleteCollection",
      divider: true,
      run: () => emit("manage", "deleteCollection", item),
    },
  ];
}
</script>
<template>
  <ShelfOverview
    area="collections"
    :items="directory.collections"
    :busy="busy"
    :needs-library="!directory.libraries.length"
    :actions="actions"
    @create="emit('manage', 'collection')"
  />
</template>
