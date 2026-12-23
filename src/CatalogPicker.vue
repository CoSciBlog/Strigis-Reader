<script setup lang="ts">
import { Plus } from "@lucide/vue";
import { onMounted, ref } from "vue";
import { catalog, type Library, type Named } from "./catalog";
import CatalogForm from "./tools/CatalogForm.vue";
import { type Feed, listFeeds } from "./tools/feeds";
import { useLabels } from "./tools/service";

const props = defineProps<{ library?: Library; selected?: Named[] }>();
const emit = defineEmits<{ close: []; saved: []; select: [items: Named[]] }>();
const { t, failure } = useLabels();
const dialog = ref<HTMLDialogElement>();
const chosen = ref((props.library?.catalogs ?? props.selected ?? []).map((c) => c.id));
const feeds = ref<Feed[]>([]);
const adding = ref(false);
const busy = ref(false);
const loaded = ref(false);
const error = ref("");

async function refresh() {
  loaded.value = false;
  error.value = "";
  try {
    feeds.value = await listFeeds();
    loaded.value = true;
  } catch (e) {
    error.value = failure(e);
  }
}
function created(id: string) {
  adding.value = false;
  chosen.value.push(id);
  void refresh();
}
async function apply() {
  if (busy.value || !loaded.value) return;
  busy.value = true;
  error.value = "";
  try {
    const selected = feeds.value
      .filter((f) => chosen.value.includes(f.id))
      .map(({ id, name }) => ({ id, name }));
    if (props.library) {
      await catalog({
        op: "setCatalogs",
        library: props.library.id,
        catalogs: selected.map((f) => f.id),
      });
      emit("saved");
    } else if (selected.length) emit("select", selected);
    else throw new Error("catalogMissing");
    dialog.value?.close();
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
  }
}
onMounted(() => {
  dialog.value?.showModal();
  void refresh();
});
</script>
<template>
  <dialog
    ref="dialog"
    class="shelf-editor"
    :aria-label="t('catalogs')"
    @cancel="busy && $event.preventDefault()"
    @close="emit('close')"
  >
    <div v-if="adding" class="tools">
      <CatalogForm v-model:busy="busy" @saved="created" @cancel="adding = false" />
    </div>
    <form v-else class="stack" @submit.prevent="apply">
      <h2>{{ t("catalogs") }}<template v-if="library"> · {{ library.name }}</template></h2>
      <p>{{ t("feeds.sourceHint") }}</p>
      <p v-if="error" class="warning" role="alert">{{ error }}</p>
      <button v-if="!loaded && error" type="button" class="chip" @click="refresh">
        {{ t("feeds.retry") }}
      </button>
      <p v-else-if="!loaded" role="status">{{ t("read.loading") }}</p>
      <div v-else-if="feeds.length" class="stack sources">
        <label v-for="feed in feeds" :key="feed.id" class="chip">
          <input type="checkbox" v-model="chosen" :value="feed.id" :disabled="busy">
          <span class="grow">{{ feed.name }}<small>{{ feed.server }}</small></span>
        </label>
      </div>
      <button type="button" class="chip" :disabled="busy || !loaded" @click="adding = true">
        <Plus aria-hidden="true" />{{ t("feeds.add") }}
      </button>
      <div class="tools editor-actions">
        <button type="button" class="chip" :disabled="busy" @click="dialog?.close()">
          {{ t("cancel") }}
        </button>
        <button
          type="submit"
          class="action"
          :disabled="busy || !loaded || (!library && !chosen.length)"
        >
          {{ t("feeds.apply") }}
        </button>
      </div>
    </form>
  </dialog>
</template>
<style scoped>
.sources {
  max-height: 40dvh;
  overflow: auto;
  padding: 0.3rem;
}
.sources label {
  cursor: pointer;
  white-space: normal;
}
.sources small {
  display: block;
  color: var(--secondary);
}
</style>
