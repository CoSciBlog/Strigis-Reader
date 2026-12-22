<script setup lang="ts">
import { Cloud, CloudCheck, Pencil, Plus, Trash2 } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { type CloudConnection, catalog, listConnections } from "./catalog";
import NetworkFolders from "./NetworkFolders.vue";
import { android } from "./reader/device";

const { t, te } = useI18n();
const native = isTauri();
const items = ref<CloudConnection[]>();
const add = ref<InstanceType<typeof NetworkFolders>>();
const dialog = ref<HTMLDialogElement>();
const target = ref<CloudConnection>();
const removing = ref(false);
const name = ref("");
const busy = ref(false);
const error = ref("");
const status = ref("");

async function run(operation: () => Promise<void>) {
  busy.value = true;
  error.value = "";
  status.value = "";
  try {
    await operation();
  } catch (e) {
    const key = `shelf.errors.${String(e)}`;
    error.value = t(te(key) ? key : "shelf.errors.io");
  } finally {
    busy.value = false;
  }
}
async function load() {
  items.value = await listConnections();
}
function edit(item: CloudConnection, remove: boolean) {
  target.value = item;
  removing.value = remove;
  name.value = item.name;
  error.value = "";
  status.value = "";
  dialog.value?.showModal();
}
function confirm() {
  const item = target.value;
  if (!item || busy.value) return;
  void run(async () => {
    await catalog(
      removing.value
        ? { op: "removeConnection", id: item.id }
        : { op: "renameConnection", id: item.id, name: name.value },
    );
    dialog.value?.close();
    await load();
  });
}
function test(item: CloudConnection) {
  void run(async () => {
    await catalog({ op: "browseNetwork", config: { connection: item.id, path: "" } });
    status.value = t("connectionsUi.success", { name: item.name });
  });
}
onMounted(() => {
  if (native) void run(load);
});
</script>

<template>
  <div class="catalog">
    <p v-if="!native" class="panel notice">{{ t("tools.native") }}</p>
    <template v-else>
      <div class="tools heading">
        <p class="grow">{{ t("connectionsUi.intro") }}</p>
        <button type="button" class="action" :disabled="busy" @click="add?.open()">
          <Plus aria-hidden="true" />{{ t("connectionsUi.add") }}
        </button>
      </div>
      <p v-if="error" role="alert" class="warning">{{ error }}</p>
      <p v-if="status" role="status" class="panel notice">{{ status }}</p>
      <section v-if="items && !items.length" class="welcome panel">
        <Cloud aria-hidden="true" />
        <h2>{{ t("connectionsUi.empty") }}</h2>
        <p>{{ t("connectionsUi.providers") }}</p>
      </section>
      <ul v-else class="library-overview stack">
        <li class="panel stack" v-for="item in items" :key="item.id">
          <div class="tools">
            <Cloud class="logo" aria-hidden="true" />
            <div class="grow summary">
              <h2>{{ item.name }}</h2>
              <p>
                {{ t(`net.providers.${item.provider}`) }} · {{ t("connectionsUi.uses", item.uses) }}
              </p>
            </div>
            <div class="tools controls">
              <button type="button" class="chip" :disabled="busy" @click="test(item)">
                <CloudCheck aria-hidden="true" />{{ t("connectionsUi.test") }}
              </button>
              <button
                type="button"
                class="chip"
                :disabled="busy"
                :aria-label="t('connectionsUi.rename')"
                :title="t('connectionsUi.rename')"
                @click="edit(item, false)"
              >
                <Pencil aria-hidden="true" />
              </button>
              <button
                type="button"
                class="chip"
                :disabled="busy || !!item.uses"
                :aria-label="t('connectionsUi.remove')"
                :title="t('connectionsUi.remove')"
                @click="edit(item, true)"
              >
                <Trash2 aria-hidden="true" />
              </button>
            </div>
          </div>
          <p v-if="item.uses" class="hint">{{ t("connectionsUi.locked") }}</p>
        </li>
      </ul>
      <NetworkFolders ref="add" cloud-mode :system-smb="android" :busy="busy" @saved="run(load)" />
      <dialog
        ref="dialog"
        :aria-label="t(removing ? 'connectionsUi.remove' : 'connectionsUi.rename')"
        @cancel="busy && $event.preventDefault()"
      >
        <form class="stack" @submit.prevent="confirm">
          <h2>{{ t(removing ? "connectionsUi.remove" : "connectionsUi.rename") }}</h2>
          <p v-if="removing">{{ t("connectionsUi.confirm", { name: target?.name }) }}</p>
          <label v-else
            >{{ t("connectionsUi.name")
            }}<input type="text" required maxlength="100" v-model="name"></label
          >
          <p v-if="error" role="alert" class="warning">{{ error }}</p>
          <div class="tools">
            <button type="button" class="chip" :disabled="busy" @click="dialog?.close()">
              {{ t("cancel") }}
            </button>
            <button type="submit" class="action" :disabled="busy || !name.trim()">
              {{ t(removing ? "connectionsUi.remove" : "shelf.save") }}
            </button>
          </div>
        </form>
      </dialog>
    </template>
  </div>
</template>
<style scoped>
.heading .grow {
  flex-basis: 21rem;
  max-width: 46rem;
}
.heading {
  justify-content: space-between;
}
.logo {
  background: var(--selected);
  color: var(--primary);
  padding: 0.7rem;
  width: 3rem;
  height: 3rem;
  border-radius: var(--radius);
}
.tools .summary {
  flex-basis: 13rem;
}
.summary p,
.hint {
  color: var(--secondary);
  font-size: 0.92rem;
}
.controls .chip:first-child {
  flex-grow: 1;
}
@container content (width < 32rem) {
  .controls,
  .heading button {
    width: 100%;
  }
  .tools .summary {
    flex-basis: 8rem;
  }
}
</style>
