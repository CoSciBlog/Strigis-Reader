<script setup lang="ts">
import { CheckCircle, FolderOpen, LogIn } from "@lucide/vue";
import { computed, onBeforeUnmount, ref } from "vue";
import { useI18n } from "vue-i18n";
import { catalog, type DriveProvider, type NetworkConfig } from "./catalog";

const props = defineProps<{ provider: DriveProvider; android: boolean; connected: boolean }>();
const emit = defineEmits<{
  connected: [config?: NetworkConfig];
  error: [error: unknown];
  clear: [];
}>();
const { t } = useI18n();
const label = computed(() => t(`net.providers.${props.provider}`));
const client = ref(""),
  secret = ref(""),
  code = ref("");
const busy = ref(false);
type SignIn = { ticket: string; userCode: string };
const login = ref<SignIn>();
let timer = 0,
  generation = 0;

function discard(ticket: string) {
  void catalog({ op: "driveCancel", ticket }).catch(() => emit("error", "networkIo"));
}
function reset() {
  generation++;
  window.clearTimeout(timer);
  if (login.value) discard(login.value.ticket);
  login.value = undefined;
  secret.value = "";
  code.value = "";
  busy.value = false;
}
onBeforeUnmount(reset);

async function choose(direct: boolean) {
  if (busy.value) return;
  const run = ++generation;
  busy.value = true;
  emit("clear");
  try {
    if (!direct) {
      const config = await catalog<NetworkConfig | null>({
        op: "drivePick",
        provider: props.provider,
      });
      if (config && generation === run) emit("connected", config);
      return;
    }
    const data = await catalog<SignIn>({
      op: "driveLogin",
      provider: props.provider,
      client: client.value,
      secret: secret.value,
    });
    if (run !== generation) {
      discard(data.ticket);
      return;
    }
    login.value = data;
    if (props.provider !== "dropbox") schedule();
  } catch (error) {
    if (run === generation) emit("error", error);
  } finally {
    if (run === generation) {
      secret.value = "";
      busy.value = false;
    }
  }
}
function schedule() {
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void finish(), props.provider === "onedrive" ? 2500 : 700);
}
async function finish(launch = false) {
  if (!login.value || busy.value) return;
  const run = generation;
  window.clearTimeout(timer);
  busy.value = true;
  try {
    const config = await catalog<NetworkConfig | null>({
      op: "driveFinish",
      ticket: login.value.ticket,
      code: launch ? "launch" : code.value,
    });
    if (run !== generation) return;
    if (config) {
      login.value = undefined;
      code.value = "";
      emit("connected", config);
    } else schedule();
  } catch (error) {
    if (run === generation) {
      reset();
      emit("error", error);
    }
  } finally {
    if (run === generation) busy.value = false;
  }
}
</script>
<template>
  <div class="stack drive">
    <div v-if="connected" class="tools">
      <CheckCircle aria-hidden="true" /><strong class="grow">{{
        t("drive.ready", { name: label })
      }}</strong>
      <button type="button" class="chip" @click="emit('connected')">{{ t("drive.change") }}</button>
    </div>
    <template v-else-if="login">
      <template v-if="provider === 'onedrive'">
        <p>{{ t("drive.device") }}</p>
        <strong class="device-code">{{ login.userCode }}</strong>
        <button type="button" class="chip" :disabled="busy" @click="finish(true)">
          {{ t("drive.microsoft") }}
        </button>
      </template>
      <template v-if="provider === 'dropbox'">
        <label
          >{{ t("drive.code")
          }}<input
            type="password"
            maxlength="2048"
            v-model.trim="code"
            autocomplete="off"
            @keydown.enter.prevent="code && finish()"
          ></label
        >
        <button type="button" class="action" :disabled="!code || busy" @click="finish()">
          {{ t("drive.complete") }}
        </button>
      </template>
      <p v-else role="status">{{ t("drive.wait") }}</p>
      <button type="button" class="quiet" @click="reset">{{ t("drive.cancel") }}</button>
    </template>
    <template v-else>
      <p class="network-hint">
        {{ t(android ? "drive.android" : "drive.windows", { name: label }) }}
      </p>
      <button type="button" class="chip" :disabled="busy" @click="choose(false)">
        <FolderOpen aria-hidden="true" />{{ t("drive.pick", { name: label }) }}
      </button>
      <details v-if="!(android && provider === 'googledrive')">
        <summary>{{ t("drive.direct", { name: label }) }}</summary>
        <div class="stack">
          <p>{{ t(`drive.${provider}`) }}</p>
          <label
            >{{ t(provider === "dropbox" ? "drive.key" : "drive.client")
            }}<input
              type="text"
              maxlength="256"
              v-model.trim="client"
              autocomplete="off"
              spellcheck="false"
              autocapitalize="off"
            ></label
          >
          <label v-if="provider === 'googledrive'"
            >{{ t("drive.secret")
            }}<input
              type="password"
              maxlength="512"
              v-model.trim="secret"
              autocomplete="new-password"
            ></label
          >
          <button
            class="chip"
            type="button"
            :disabled="busy || !client || (provider === 'googledrive' && !secret)"
            @click="choose(true)"
          >
            <LogIn aria-hidden="true" />{{ t("drive.login", { name: label }) }}
          </button>
        </div>
      </details>
    </template>
  </div>
</template>
<style scoped>
.drive {
  padding: 0.85rem;
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  min-width: 0;
}
.drive summary {
  cursor: pointer;
  color: var(--primary);
  padding-block: 0.55rem;
}
.drive p {
  line-height: 1.55;
  overflow-wrap: anywhere;
}
.drive button {
  white-space: normal;
  height: auto;
  min-height: var(--tap);
  justify-content: center;
}
.device-code {
  text-align: center;
  font-size: 1.35rem;
  letter-spacing: 0.12em;
  user-select: all;
}
</style>
