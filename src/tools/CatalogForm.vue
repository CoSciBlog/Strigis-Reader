<script setup lang="ts">
import { ref } from "vue";
import { service, useLabels } from "./service";

const emit = defineEmits<{ saved: [id: string]; cancel: [] }>();
const { t, failure } = useLabels();
const form = ref({ name: "", server: "", user: "", password: "" });
const busy = defineModel<boolean>("busy", { default: false });
const error = ref("");
async function save() {
  if (busy.value) return;
  busy.value = true;
  error.value = "";
  try {
    const id = await service<string>("opds", "save", form.value);
    form.value.password = "";
    emit("saved", id);
  } catch (e) {
    error.value = failure(e);
  } finally {
    busy.value = false;
  }
}
</script>
<template>
  <form class="panel" autocomplete="off" @submit.prevent="save">
    <p v-if="error" role="alert" class="warning">{{ error }}</p>
    <h2>{{ t("feeds.add") }}</h2>
    <div class="fields">
      <label>{{ t("feeds.name") }}<input required maxlength="100" v-model.trim="form.name"></label>
      <label
        >{{ t("cloud.server")
        }}<input type="url" pattern="https://.+" required v-model.trim="form.server"></label
      >
      <label>{{ t("cloud.user") }}<input autocomplete="off" v-model.trim="form.user"></label>
      <label
        >{{ t("cloud.password")
        }}<input type="password" autocomplete="new-password" v-model="form.password"></label
      >
    </div>
    <p>{{ t("feeds.login") }}</p>
    <div class="rowbar">
      <button type="submit" class="action" :disabled="busy">{{ t("feeds.save") }}</button>
      <button type="button" class="quiet" :disabled="busy" @click="emit('cancel')">
        {{ t("cancel") }}
      </button>
    </div>
  </form>
</template>
