<script setup lang="ts">
import { Check, Plus, Search, X } from "@lucide/vue";
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { type Book, type Candidate, catalog, type Named } from "./catalog";

export type MembershipTarget =
  { book: Book } | { collection: Named } | { folder: string; books: Book[] };
const props = defineProps<{
  target: MembershipTarget;
  library: Named;
  collections: Named[];
  busy: boolean;
  problem: string;
}>();
const emit = defineEmits<{ close: []; add: [collection: string, ids: string[]] }>();
const { t, locale } = useI18n();
const dialog = ref<HTMLDialogElement>();
const choices = shallowRef<Candidate[]>();
const failed = ref(false);
const query = ref("");
const limit = ref(40);
const picked = ref<string[]>([]);
watch(query, () => {
  limit.value = 40;
});
const matches = computed(() => {
  const search = query.value.trim().toLocaleLowerCase(locale.value);
  const items = choices.value ?? [];
  return search
    ? items.filter((item) =>
        [item.title, item.author].join(" ").toLocaleLowerCase(locale.value).includes(search),
      )
    : items;
});
const books = computed(() => {
  const target = props.target;
  if ("folder" in target) return target.books;
  return "book" in target ? [target.book] : [];
});
const remaining = computed(() => {
  const counts = new Map(props.collections.map((c) => [c.id, books.value.length]));
  for (const book of books.value) {
    for (const id of book.collections) {
      if (counts.has(id)) counts.set(id, (counts.get(id) ?? 0) - 1);
    }
  }
  return counts;
});
function addTo(id: string) {
  const missing = books.value.filter((b) => !b.collections.includes(id));
  if (missing.length)
    emit(
      "add",
      id,
      missing.map((b) => b.id),
    );
}
onBeforeUnmount(() => dialog.value?.close());
onMounted(async () => {
  dialog.value?.showModal();
  if ("collection" in props.target) {
    try {
      choices.value = await catalog<Candidate[]>({
        op: "candidates",
        id: props.target.collection.id,
      });
    } catch {
      failed.value = true;
    }
  }
});
</script>
<template>
  <dialog
    ref="dialog"
    class="membership"
    aria-labelledby="membership-title"
    @close="$emit('close')"
  >
    <div class="stack">
      <div class="tools">
        <h2 class="grow" id="membership-title">
          {{
            t(
              "folder" in target
                ? "shelf.assignFolder"
                : "book" in target
                  ? "shelf.assign"
                  : "shelf.addBooks",
            )
          }}
        </h2>
        <button class="chip" type="button" :aria-label="t('close')" @click="dialog?.close()">
          <X aria-hidden="true" />
        </button>
      </div>
      <p v-if="problem || failed" role="alert" class="warning">
        {{ problem || t("shelf.errors.database") }}
      </p>
      <template v-if="!('collection' in target)">
        <strong>{{ "book" in target ? target.book.title : target.folder }}</strong>
        <p v-if="'folder' in target">{{ t("shelf.folderScope", books.length) }}</p>
        <p v-if="!collections.length">{{ t("shelf.noTarget", { name: library.name }) }}</p>
        <div v-else class="membership-list">
          <button
            type="button"
            v-for="item in collections"
            :key="item.id"
            class="choice"
            :disabled="busy || !remaining.get(item.id)"
            @click="addTo(item.id)"
          >
            <Check v-if="!remaining.get(item.id)" aria-hidden="true" />
            <Plus v-else aria-hidden="true" />
            <span
              >{{ item.name }}
              <small v-if="!remaining.get(item.id)">{{ t("shelf.alreadyAdded") }}</small>
              <small v-else-if="'folder' in target">{{
                t("shelf.addCount", remaining.get(item.id) ?? 0)
              }}</small>
            </span>
          </button>
        </div>
        <a class="chip" href="#collections" @click="dialog?.close()">{{
          t("shelf.allCollections")
        }}</a>
      </template>
      <template v-else-if="'collection' in target">
        <strong>{{ target.collection.name }} · {{ library.name }}</strong>
        <p v-if="!choices && !failed" role="status">{{ t("shelf.loadingBooks") }}</p>
        <p v-else-if="choices && !choices.length">{{ t("shelf.noCandidates") }}</p>
        <template v-else-if="choices">
          <div class="search">
            <Search aria-hidden="true" /><input
              type="search"
              v-model="query"
              :placeholder="t('shelf.searchBooks')"
              :aria-label="t('shelf.searchBooks')"
            >
          </div>
          <div class="membership-list">
            <p v-if="!matches.length">{{ t("shelf.noMatch") }}</p>
            <label v-for="item in matches.slice(0, limit)" :key="item.id" class="choice">
              <input type="checkbox" v-model="picked" :value="item.id">
              <span>{{ item.title }}<small>{{ item.author }}</small></span>
            </label>
            <button type="button" class="chip" v-if="limit < matches.length" @click="limit += 40">
              {{ t("shelf.moreBooks") }}
            </button>
          </div>
          <div class="tools picker-actions">
            <span aria-live="polite">{{ t("shelf.selected", picked.length) }}</span>
            <button
              type="button"
              class="action"
              :disabled="busy || !picked.length"
              @click="$emit('add', target.collection.id, picked)"
            >
              <Plus aria-hidden="true" />{{ t("shelf.addBooks") }}
            </button>
          </div>
        </template>
      </template>
    </div>
  </dialog>
</template>
<style scoped>
.picker-actions {
  justify-content: space-between;
}
.picker-actions .action {
  flex: 1 0 auto;
  justify-content: center;
}
.picker-actions span {
  flex: 1 0 auto;
}
.membership-list {
  overflow: auto;
  max-height: min(42vh, 24rem);
  padding: 0.35rem;
  overscroll-behavior: contain;
}
.choice {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  width: 100%;
  text-align: start;
  min-height: var(--tap);
  padding: 0.55rem;
  border-radius: var(--radius);
}
.membership-list .choice:where(:has(:focus-visible)) {
  outline: var(--focus);
  outline-offset: -2px;
}
.choice input {
  flex: none;
}
.choice small {
  display: block;
  color: var(--secondary);
}
.choice:hover,
.choice:has(:checked) {
  background: var(--selected);
}
.choice svg {
  color: var(--primary);
}
</style>
