<script setup lang="ts">
import { ArrowUp, Cloud, Folder, FolderPlus, Unlink, X } from "@lucide/vue";
import { computed, nextTick, reactive, ref, useId, watch } from "vue";
import { useI18n } from "vue-i18n";
import {
  type Action,
  type CloudConnection,
  catalog,
  type DriveProvider,
  type Library,
  listConnections,
  type NetworkConfig,
  type NetworkInput,
  type NetworkProvider,
  type NetworkSource,
  type Progress,
} from "./catalog";

import DriveLogin from "./DriveLogin.vue";
import { davAddress } from "./davAddress";

const props = defineProps<{
  library?: Library;
  draftName?: string;
  cloudMode?: boolean;
  systemSmb?: boolean;
  busy: boolean;
  progress?: Progress;
  problem?: string;
  submit?: (action: Action) => Promise<void>;
}>();
const emit = defineEmits<{
  clear: [];
  select: [name: string, config: NetworkInput, split: boolean];
  saved: [];
}>();
const { t, te, locale } = useI18n();
const labelId = useId();
const dialog = ref<HTMLDialogElement>();
const providers: NetworkProvider[] = [
  "nextcloud",
  "webdav",
  "ftp",
  "smb",
  "onedrive",
  "googledrive",
  "dropbox",
];
const defaults = (provider: NetworkProvider): NetworkConfig => ({
  provider,
  server: "",
  path: "",
  user: "",
  password: "",
  allowPlainFtp: false,
});
const form = reactive(defaults("nextcloud"));
const drive = computed<DriveProvider | undefined>(() => {
  const p = form.provider;
  if (!connection.value && (p === "onedrive" || p === "googledrive" || p === "dropbox")) return p;
  return undefined;
});
function grantDrive(config?: NetworkConfig) {
  if (!drive.value || (config && config.provider !== drive.value)) return;
  Object.assign(form, config ?? defaults(drive.value));
  clear();
}
const name = ref("");
const split = ref(false);
const choices = ref<CloudConnection[]>([]);
const connection = ref("");
const selected = computed(() => choices.value.find((c) => c.id === connection.value));
const saving = ref(false);
function serverAddress() {
  return form.provider === "nextcloud" || form.provider === "webdav"
    ? davAddress(form.server)
    : form.server;
}
function completeServer() {
  if (!connection.value) form.server = serverAddress();
}
function input(): NetworkInput {
  return connection.value ? { connection: connection.value, path: form.path } : { ...form };
}
const error = ref("");
const loading = ref(false);
const access = ref(false);
const listing = ref<{ folders: string[]; books: number }>();
const panel = ref<HTMLElement>();
const removing = ref<NetworkSource>();
const adding = ref(true);
const saved = computed(() => props.library?.network ?? []);
const recursive = computed(() => props.library?.recursive ?? true);
const systemSmb = computed(() => props.library?.systemSmb ?? props.systemSmb);
const system = computed(() => !connection.value && form.provider === "smb" && systemSmb.value);
const parts = computed(() => form.path.split("/").filter(Boolean));
const ready = computed(
  () =>
    !loading.value &&
    !props.busy &&
    !saving.value &&
    (selected.value ||
      system.value ||
      (form.server.trim() &&
        (form.provider !== "ftp" || form.allowPlainFtp) &&
        (form.provider !== "nextcloud" || (form.user.trim() && form.password)))),
);
const suggested = computed(() =>
  [
    selected.value?.name.replaceAll(/[\\/]/g, "·") ?? t(`net.providers.${form.provider}`),
    parts.value.at(-1),
  ]
    .filter(Boolean)
    .join(" · ")
    .slice(0, 100),
);
const submitLabel = computed(() => {
  if (loading.value) return "net.loading";
  if (props.cloudMode) return system.value ? "connectionsUi.pickSave" : "connectionsUi.save";
  if (!props.library && (system.value || listing.value)) return "shelf.selectSource";
  if (system.value) return "net.pick";
  return listing.value ? "net.connect" : "net.browse";
});
let revision = 0;
watch(connection, () => {
  Object.assign(form, defaults("nextcloud"));
  name.value = "";
  clear();
});

function clear() {
  emit("clear");
  error.value = "";
  listing.value = undefined;
  split.value = false;
}
watch(
  () => form.provider,
  (provider) => {
    Object.assign(form, defaults(provider));
    if (!props.cloudMode) name.value = "";
    clear();
  },
);
watch(serverAddress, () => {
  if (!drive.value) form.password = "";
  clear();
});
watch(() => [form.path, form.user, form.password, form.allowPlainFtp], clear);
function reset() {
  revision++;
  choices.value = [];
  connection.value = "";
  loading.value = false;
  removing.value = undefined;
  adding.value = !saved.value.length;
  name.value = "";
  Object.assign(form, defaults("nextcloud"));
  clear();
}
function failure(e: unknown) {
  const key = `shelf.errors.${String(e)}`;
  error.value = t(te(key) ? key : "shelf.errors.networkIo");
}
async function inspect(path: string) {
  if (!ready.value) return;
  completeServer();
  form.path = path;
  clear();
  loading.value = true;
  const token = ++revision;
  try {
    const result = await catalog<{ folders: string[]; books: number }>({
      op: "browseNetwork",
      config: input(),
    });
    if (token !== revision) return;
    listing.value = {
      ...result,
      folders: result.folders.sort(new Intl.Collator(locale.value, { numeric: true }).compare),
    };
    await nextTick();
    dialog.value?.scrollTo(0, 0);
    panel.value?.focus({ preventScroll: true });
  } catch (e) {
    if (token === revision) failure(e);
  } finally {
    if (token === revision) loading.value = false;
  }
}
async function grant() {
  try {
    access.value = await catalog<boolean>({ op: "localAccess" });
    if (!access.value) failure("permission");
    else error.value = "";
  } catch (e) {
    failure(e);
  }
}
async function open() {
  reset();
  dialog.value?.showModal();
  if (props.cloudMode) return;
  const token = revision;
  try {
    const rows = await listConnections();
    if (token === revision) choices.value = rows;
  } catch (e) {
    if (token === revision) failure(e);
  }
}
defineExpose({ open });
async function connect() {
  if (!ready.value) return;
  if (props.cloudMode) {
    completeServer();
    if (!name.value.trim()) return;
    saving.value = true;
    error.value = "";
    try {
      await catalog({ op: "saveConnection", name: name.value, config: { ...form } });
      dialog.value?.close();
      emit("saved");
    } catch (e) {
      failure(e);
    } finally {
      saving.value = false;
    }
    return;
  }
  if (!listing.value && !system.value) return inspect(form.path);
  const displayName = name.value.trim() || suggested.value;
  if (!props.library || !props.submit) {
    emit("select", split.value ? suggested.value : displayName, input(), split.value);
    dialog.value?.close();
    return;
  }
  saving.value = true;
  try {
    await props.submit({
      op: "connectNetwork",
      library: props.library.id,
      name: displayName,
      config: input(),
    });
    await nextTick();
    if (!props.problem) dialog.value?.close();
  } finally {
    saving.value = false;
  }
}
async function remove(source: string) {
  if (!props.library || !props.submit) return;
  await props.submit({ op: "disconnectNetwork", library: props.library.id, source });
  await nextTick();
  if (!props.problem) reset();
}
</script>
<template>
  <dialog
    ref="dialog"
    class="network-dialog"
    :aria-labelledby="labelId"
    @close="reset"
    @cancel="(busy || saving) && $event.preventDefault()"
  >
    <div class="stack">
      <div class="tools">
        <h2 :id="labelId">{{ t(cloudMode ? "connectionsUi.add" : "net.title") }}</h2>
        <div class="grow"></div>
        <button
          type="button"
          :disabled="busy || saving"
          class="chip"
          :aria-label="t('close')"
          @click="dialog?.close()"
        >
          <X />
        </button>
      </div>
      <template v-if="removing">
        <p>{{ t("net.confirm", { name: removing.name }) }}</p>
        <div class="tools">
          <button type="button" class="chip" :disabled="busy" @click="reset">
            {{ t("cancel") }}
          </button>
          <button type="button" class="action" :disabled="busy" @click="remove(removing.id)">
            {{ t("net.remove") }}
          </button>
        </div>
      </template>
      <template v-else-if="!adding && library">
        <p>{{ t("net.saved", { library: library.name }) }}</p>
        <div v-for="source of saved" :key="source.id" class="tools network-row">
          <Folder />
          <div class="grow">
            <strong>{{ source.name }}</strong>
            <div>{{ t(`net.providers.${source.provider}`) }}</div>
          </div>
          <button type="button" class="chip" @click="removing = source">
            <Unlink />{{ t("net.remove") }}
          </button>
        </div>
        <button type="button" class="action" @click="adding = true">
          <FolderPlus />{{ t("net.add") }}
        </button>
      </template>
      <form v-else class="stack" autocomplete="off" @submit.prevent="connect">
        <fieldset :disabled="loading || busy || saving" class="stack">
          <label v-if="cloudMode"
            >{{ t("connectionsUi.name") }}
            <input type="text" required maxlength="100" v-model="name" autocomplete="off">
          </label>
          <div v-if="listing" class="tools network-account">
            <Cloud /><strong class="grow">{{
              selected?.name ?? t(`net.providers.${form.provider}`)
            }}</strong>
            <button type="button" class="chip" @click="clear">{{ t("net.change") }}</button>
          </div>
          <div v-else class="stack">
            <label v-if="choices.length"
              >{{ t("connectionsUi.choose") }}
              <select v-model="connection">
                <option value="">{{ t("connectionsUi.manual") }}</option>
                <option v-for="c in choices" :key="c.id" :value="c.id">
                  {{ c.name }} · {{ t(`net.providers.${c.provider}`) }}
                </option>
              </select>
            </label>
            <p v-if="selected" class="network-hint">{{ t("connectionsUi.relative") }}</p>
            <template v-else>
              <label
                >{{ t("net.provider") }}
                <select v-model="form.provider">
                  <option v-for="p in providers" :key="p" :value="p">
                    {{ t(`net.providers.${p}`) }}
                  </option>
                </select>
              </label>
              <DriveLogin
                v-if="drive"
                :key="drive"
                :provider="drive"
                :android="!!systemSmb"
                :connected="!!form.password"
                @connected="grantDrive"
                @error="failure"
                @clear="clear"
              />
              <p v-else class="network-hint">
                {{ t(system ? "net.androidSmb" : `net.hints.${form.provider}`) }}
              </p>
              <template v-if="!system && !drive">
                <label
                  >{{ t("net.server")
                  }}<input
                    type="text"
                    required
                    v-model.trim="form.server"
                    @blur="completeServer"
                    :placeholder="t(`net.samples.${form.provider}`)"
                    autocapitalize="off"
                    spellcheck="false"
                    maxlength="1024"
                  ></label
                >
                <div v-if="form.provider !== 'smb'" class="network-login">
                  <label
                    >{{ t("net.user")
                    }}<input
                      type="text"
                      v-model="form.user"
                      autocomplete="off"
                      autocapitalize="off"
                      spellcheck="false"
                      maxlength="512"
                    ></label
                  >
                  <label
                    >{{ t("net.password")
                    }}<input
                      type="password"
                      v-model="form.password"
                      autocomplete="new-password"
                      maxlength="4096"
                    ></label
                  >
                </div>
                <label v-if="form.provider === 'ftp'" class="network-plain"
                  ><input type="checkbox" v-model="form.allowPlainFtp">{{ t("net.plain") }}</label
                >
              </template>
            </template>
            <button
              type="button"
              v-if="systemSmb && !system && !drive && !selected"
              class="chip"
              :disabled="access"
              @click="grant"
            >
              {{ t(access ? "net.granted" : "net.grant") }}
            </button>
          </div>
          <template v-if="!system && (!drive || form.password)">
            <label
              >{{ t("net.path")
              }}<input
                type="text"
                v-model="form.path"
                autocapitalize="off"
                spellcheck="false"
                maxlength="2048"
                placeholder="/"
                :readonly="!!listing"
              ></label
            >
            <div class="tools" v-if="listing && parts.length">
              <button
                type="button"
                class="chip"
                :disabled="!ready"
                @click="inspect(parts.slice(0, -1).join('/'))"
              >
                <ArrowUp />{{ t("net.up") }}
              </button>
            </div>
            <section
              v-if="listing"
              tabindex="-1"
              ref="panel"
              class="network-list"
              :aria-label="t('net.path')"
            >
              <p role="status">
                {{
                  !cloudMode && !listing.books && listing.folders.length && recursive
                    ? t("net.nested")
                    : t("net.found", { count: listing.books }, listing.books)
                }}
              </p>
              <button
                type="button"
                v-for="folder of listing.folders"
                :key="folder"
                @click="inspect([...parts, folder].join('/'))"
              >
                <Folder />{{ folder }}
              </button>
            </section>
          </template>
          <button
            v-if="cloudMode && !listing && !system && (!drive || form.password)"
            type="button"
            class="chip"
            :disabled="!ready"
            @click="inspect(form.path)"
          >
            <Folder />{{ t("net.browse") }}
          </button>
          <label v-if="!library && !cloudMode && (listing || system)" class="network-plain">
            <input type="checkbox" v-model="split">
            {{ t("shelf.splitFolders") }}
          </label>
          <label v-if="!cloudMode && !split && (listing || system)"
            >{{ t("net.name")
            }}<input type="text" v-model="name" maxlength="100" :placeholder="suggested"></label
          >
          <p v-if="split" class="network-hint">{{ t("shelf.splitHint") }}</p>
          <p v-else-if="!cloudMode && (listing || system)" class="network-hint">
            {{ t("net.offline", { library: library?.name || draftName || t("shelf.create") }) }}
            {{ t(recursive ? "net.deep" : "net.shallow") }}
          </p>
        </fieldset>
        <div v-if="busy || saving" class="tools" role="status">
          {{
            saving && progress?.busy
              ? t("shelf.stats.visited", { n: progress.visited.toLocaleString(locale) })
              : t("net.loading")
          }}
          <button
            v-if="saving && progress?.busy"
            type="button"
            class="chip"
            @click="catalog({ op: 'cancel' }).catch(failure)"
          >
            {{ t("cancel") }}
          </button>
        </div>
        <div v-else class="tools network-actions">
          <button class="chip" type="button" @click="saved.length ? reset() : dialog?.close()">
            {{ t("cancel") }}
          </button>
          <div class="grow"></div>
          <button class="action" type="submit" :disabled="!ready || (cloudMode && !name.trim())">
            {{ t(submitLabel) }}
          </button>
        </div>
      </form>
      <p v-if="error || problem" role="alert" class="warning">{{ error || problem }}</p>
    </div>
  </dialog>
</template>
<style scoped>
.catalog .network-dialog {
  width: min(35rem, 94vw);
  max-width: 94vw;
  max-height: 90dvh;
  overflow-wrap: anywhere;
  --gap: 0.75rem;
  overscroll-behavior: contain;
}
.network-account svg {
  color: var(--primary);
}
.network-actions {
  padding-top: 0.6rem;
  border-top: 1px solid var(--line);
}
.network-actions .action {
  min-height: var(--tap);
  padding: 0.55rem 0.85rem;
}
@media (max-width: 440px) {
  .catalog .network-dialog {
    padding: 0.9rem;
    --gap: 0.55rem;
  }
  .network-actions .grow {
    display: none;
  }
  .network-actions button {
    flex-grow: 1;
  }
}
.network-dialog fieldset {
  margin: 0;
  border: 0;
  padding: 0;
  min-width: 0;
}
.network-dialog label {
  display: grid;
  min-width: 0;
}
.catalog .network-dialog fieldset label:not(.network-plain) {
  gap: 0;
  grid-template-columns: minmax(0, 1fr);
  display: grid;
}
.network-dialog h2 {
  font-size: 1.28rem;
}
.network-dialog select,
.network-dialog input[type="password"] {
  margin-top: 0.25rem;
  width: 100%;
  min-width: 0;
  min-height: var(--tap);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--surface);
  padding: 0.55rem 0.85rem;
  color: inherit;
  font: inherit;
}
.network-login {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
  gap: var(--gap);
}
.catalog .network-dialog .network-plain {
  display: flex;
  flex-wrap: nowrap;
  font-size: 0.94rem;
  align-items: flex-start;
  gap: 0.65rem;
}
.network-plain input,
.network-list svg {
  flex-shrink: 0;
}
.network-list,
.network-row {
  background: var(--panel);
  border-radius: var(--radius);
  padding: 0.75rem;
}
.network-list {
  max-height: 14rem;
  overflow: auto;
}
.network-list button {
  display: flex;
  width: 100%;
  min-height: var(--tap);
  text-align: left;
  align-items: center;
  gap: 0.55rem;
  padding: 0.4rem;
  border-radius: var(--radius);
}
.network-list button:hover {
  background: var(--selected);
}
.network-hint,
.network-list p {
  font-size: 0.92rem;
  color: var(--secondary);
}
</style>
