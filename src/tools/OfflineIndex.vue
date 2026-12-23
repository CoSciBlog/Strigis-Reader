<script setup lang="ts">
import { onBeforeUnmount, ref } from "vue";
import type { Feed } from "./feeds";
import { service, useLabels } from "./service";

const props = defineProps<{ feed: Feed; disabled: boolean }>();
const emit = defineEmits<{ busy: [value: boolean] }>();
const { t, failure } = useLabels();
const count = ref(props.feed.indexed ?? 0),
  query = ref(""),
  error = ref(""),
  building = ref(false),
  offset = ref(0);
const rows = ref<{ title: string; author: string; summary: string; formats: string }[]>();
async function run(op: "index" | "offlineSearch" | "clearIndex", start = 0) {
  if (props.disabled) return;
  emit("busy", true);
  error.value = "";
  building.value = op === "index";
  try {
    const catalog = props.feed.id;
    if (op === "offlineSearch") {
      rows.value = await service("opds", op, { catalog, query: query.value, offset: start });
      offset.value = start;
    } else {
      count.value = (await service<number>("opds", op, { catalog })) ?? 0;
      rows.value = undefined;
    }
  } catch (e) {
    error.value = failure(e);
  } finally {
    building.value = false;
    emit("busy", false);
  }
}
function cancel() {
  if (building.value)
    void service("opds", "cancel").catch((e) => {
      error.value = failure(e);
    });
}
onBeforeUnmount(cancel);
</script>
<template>
  <details>
    <summary>{{ t("transfer.index") }} ({{ count }})</summary>
    <div class="stack">
      <p>{{ t("transfer.indexHint") }}</p>
      <div class="rowbar">
        <button v-if="building" type="button" class="quiet" @click="cancel">
          {{ t("cancel") }}
        </button>
        <button v-else type="button" class="quiet" :disabled="disabled" @click="run('index')">
          {{ t("transfer.build") }}
        </button>
        <button
          v-if="count"
          type="button"
          class="quiet"
          :disabled="disabled"
          @click="run('clearIndex')"
        >
          {{ t("transfer.clear") }}
        </button>
      </div>
      <p v-if="error" role="alert" class="warning">{{ error }}</p>
      <form v-if="count" class="stack" @submit.prevent="run('offlineSearch')">
        <label
          >{{ t("transfer.query")
          }}<input type="search" maxlength="128" v-model="query" @input="rows = undefined"></label
        >
        <button type="submit" class="action" :disabled="disabled">{{ t("transfer.find") }}</button>
      </form>
      <template v-if="rows">
        <p v-if="!rows.length">{{ t("transfer.noMatches") }}</p>
        <div v-for="(row, i) in rows.slice(0, 50)" :key="i">
          <strong>{{ row.title }}</strong>
          <p>{{ row.author }} · {{ row.formats }}</p>
          <p v-if="row.summary">{{ row.summary }}</p>
        </div>
        <div class="rowbar">
          <button
            v-if="offset"
            type="button"
            class="quiet"
            :disabled="disabled"
            @click="run('offlineSearch', offset - 50)"
          >
            {{ t("feeds.previous") }}
          </button>
          <button
            v-if="rows.length > 50"
            type="button"
            class="quiet"
            :disabled="disabled"
            @click="run('offlineSearch', offset + 50)"
          >
            {{ t("feeds.next") }}
          </button>
        </div>
      </template>
    </div>
  </details>
</template>
<style scoped>
summary {
  cursor: pointer;
  color: var(--primary);
  padding-block: 0.65rem;
}
details {
  overflow-wrap: anywhere;
  min-width: 0;
}
</style>
