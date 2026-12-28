<script setup lang="ts">
import { ArrowUp, Folder } from "@lucide/vue";
import { onMounted, onUnmounted, ref } from "vue";
import { type CloudConnection, catalog, listConnections } from "../catalog";
import NewCloudFolder from "../sync/NewCloudFolder.vue";
import { useLabels } from "./service";

defineProps<{ creating: boolean }>();
const selection = defineModel<{ connection: string; path: string }>();
const { t, locale, failure } = useLabels();
const accounts = ref<CloudConnection[]>([]);
const connection = ref("");
const path = ref("");
const folders = ref<string[]>([]);
const loading = ref(true);
const error = ref("");

let disposed = false;
onUnmounted(() => {
  disposed = true;
});
onMounted(async () => {
  try {
    accounts.value = (await listConnections()).filter(
      (a) => a.canSync && ["nextcloud", "webdav"].includes(a.provider),
    );
  } catch (e) {
    error.value = failure(e);
  } finally {
    loading.value = false;
  }
});
async function browse(next: string) {
  path.value = next;
  selection.value = undefined;
  folders.value = [];
  error.value = "";
  if (!connection.value) return;
  loading.value = true;
  const config = { connection: connection.value, path: next };
  try {
    const data = await catalog<{ folders: string[] }>({ op: "browseNetwork", config });
    if (disposed) return;
    folders.value = data.folders.sort(new Intl.Collator(locale.value, { numeric: true }).compare);
    selection.value = config;
  } catch (e) {
    error.value = failure(e);
  } finally {
    loading.value = false;
  }
}
</script>
<template>
  <div class="stack">
    <label
      >{{ t("connectionsUi.choose") }}
      <select v-model="connection" :disabled="loading" required @change="browse('')">
        <option value="" disabled>{{ t("recovery.choose") }}</option>
        <option v-for="account in accounts" :key="account.id" :value="account.id">
          {{ account.name }}
        </option>
      </select>
    </label>
    <p>{{ t("recovery.link") }} <a href="#settings/connections">{{ t("connections") }}</a></p>
    <p v-if="loading">{{ t("read.loading") }}</p>
    <p v-if="error" role="alert" class="warning">{{ error }}</p>
    <template v-if="connection">
      <strong class="path">{{ t("net.path") }} · /{{ path }}</strong>
      <div v-if="path || error || creating" class="rowbar">
        <NewCloudFolder
          v-if="creating"
          :target="{ connection, path }"
          :disabled="loading || !!error"
          @created="browse"
        />
        <button
          v-if="path"
          type="button"
          class="quiet"
          :disabled="loading"
          @click="browse(path.split('/').slice(0, -1).join('/'))"
        >
          <ArrowUp aria-hidden="true" />{{ t("net.up") }}
        </button>
        <button v-if="error" type="button" class="quiet" :disabled="loading" @click="browse(path)">
          {{ t("net.browse") }}
        </button>
      </div>
      <div v-if="folders.length" class="folder-list">
        <button
          type="button"
          class="quiet"
          v-for="name in folders"
          :key="name"
          @click="browse(path ? `${path}/${name}` : name)"
        >
          <Folder aria-hidden="true" />{{ name }}
        </button>
      </div>
      <p v-if="selection">{{ t("recovery.folderHint") }}</p>
    </template>
  </div>
</template>
<style scoped>
.stack a {
  color: var(--primary);
  text-decoration: underline;
}
.folder-list {
  display: grid;
  gap: 0.3rem;
  overflow: auto;
  max-height: 14rem;
}
.folder-list button {
  justify-content: flex-start;
  text-align: start;
  overflow-wrap: anywhere;
  min-width: 0;
}
.path {
  overflow-wrap: anywhere;
}
</style>
