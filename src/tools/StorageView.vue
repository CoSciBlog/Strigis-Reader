<script setup lang="ts">
import { HardDrive, Trash2 } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { onMounted, ref } from "vue";
import { readerCache } from "../reader/engine";
import { service, useLabels } from "./service";
import TransferManager from "./TransferManager.vue";

const names = [
  "database",
  "covers",
  "reader",
  "temporary",
  "downloads",
  "logs",
  "backups",
] as const;
type Area = (typeof names)[number];
type StorageInfo = Record<Area, number> & {
  policy: { covers: number; sections: number; location: string };
  alternate: boolean;
};
const { t, bytes, failure } = useLabels(),
  native = isTauri();
const data = ref<StorageInfo>(),
  policy = ref<StorageInfo["policy"]>(),
  busy = ref(false),
  confirm = ref<Area>(),
  error = ref(""),
  result = ref("");
const clearable = ["covers", "reader", "temporary", "logs"];
async function perform(op: string, category?: Area) {
  if (busy.value) return;
  busy.value = true;
  error.value = result.value = "";
  try {
    if (category === "reader") readerCache(true);
    const info = await service<StorageInfo>(
      "storage_info",
      category === "reader" ? "inspect" : op,
      category && category !== "reader" ? { category } : op === "configure" ? policy.value : {},
    );
    info.reader = readerCache();
    data.value = info;
    policy.value = { ...info.policy };
    confirm.value = undefined;
    if (op !== "inspect") result.value = t(op === "clear" ? "tools.cleared" : "tools.saved");
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
  }
}
onMounted(() => {
  if (native) void perform("inspect");
});
</script>
<template>
  <div class="tools">
    <p v-if="!native" class="panel">{{ t("tools.native") }}</p>
    <p v-if="error" class="warning" role="alert">{{ error }}</p>
    <p v-if="result" role="status">{{ result }}</p>
    <TransferManager v-if="native" />
    <template v-if="data && policy">
      <div class="heading">
        <HardDrive />
        <div>
          <h3>{{ t("space.usage") }}</h3>
          <p>{{ t("space.help") }}</p>
        </div>
      </div>
      <section class="panel records">
        <div v-for="k in names" :key="k" class="stack">
          <div class="line">
            <strong>{{ t(`space.${k}`) }}</strong><span>{{ bytes(data[k]) }}</span>
          </div>
          <div class="bar" aria-hidden="true">
            <span
              :style="{
                width: `${(100 * data[k]) / Math.max(...names.map((n) => data?.[n] ?? 0), 1)}%`,
              }"
            ></span>
          </div>
          <div class="rowbar" v-if="clearable.includes(k) && data[k]">
            <template v-if="confirm === k"
              ><p>{{ t("space.confirm") }}</p>
              <button type="button" class="quiet" @click="confirm = undefined">
                {{ t("cancel") }}
              </button>
              <button type="button" class="quiet" :disabled="busy" @click="perform('clear', k)">
                {{ t("cloud.forget") }}
              </button></template
            >
            <button type="button" class="quiet" v-else :disabled="busy" @click="confirm = k">
              <Trash2 />{{ t("space.clear", { name: t(`space.${k}`) }) }}
            </button>
          </div>
        </div>
      </section>
      <form class="panel" @submit.prevent="perform('configure')">
        <h3>{{ t("space.limits") }}</h3>
        <div class="fields">
          <label
            >{{ t("space.coverLimit")
            }}<input
              type="number"
              min="1"
              max="2048"
              required
              v-model.number="policy.covers"
            ></label
          >
          <label
            >{{ t("space.readerLimit")
            }}<input
              type="number"
              min="1"
              max="24"
              required
              v-model.number="policy.sections"
            ></label
          >
        </div>
        <label
          >{{ t("space.location")
          }}<select v-model="policy.location" :disabled="!data.alternate">
            <option value="data">{{ t("space.data") }}</option>
            <option v-if="data.alternate" value="local">{{ t("space.local") }}</option>
          </select></label
        >
        <p>{{ t("space.notice") }}</p>
        <div class="rowbar">
          <button type="submit" class="action" :disabled="busy">{{ t("tools.save") }}</button>
        </div>
      </form>
    </template>
  </div>
</template>
