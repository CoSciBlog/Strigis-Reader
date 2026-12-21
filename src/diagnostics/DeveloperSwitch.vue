<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import { configure, native, policy, problem } from "./monitor";

const { t } = useI18n();
const busy = ref(false);
async function toggle(event: Event) {
  const box = event.target as HTMLInputElement;
  const enabled = box.checked;
  busy.value = true;
  try {
    await configure({ ...policy.value, enabled });
  } catch {
    box.checked = policy.value.enabled;
    problem.value = true;
  } finally {
    busy.value = false;
  }
}
</script>
<template>
  <section v-if="native">
    <label class="row"
      ><strong>{{ t("dev.mode") }}</strong><input
        type="checkbox"
        :checked="policy.enabled"
        :disabled="busy"
        aria-describedby="dev-notice"
        @change="toggle"
      ></label
    >
    <p id="dev-notice">{{ t("dev.notice") }}</p>
    <p v-if="problem" role="alert">{{ t("diagnosticsError") }}</p>
    <a v-if="policy.enabled" class="action" href="#settings/developer">{{ t("dev.dashboard") }}</a>
  </section>
</template>
