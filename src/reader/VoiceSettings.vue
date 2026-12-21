<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { listVoices, localVoice, voiceState, voices } from "./device";

defineProps<{ id: string }>();
const emit = defineEmits<{ select: [id: string] }>();
const { t, locale } = useI18n();
const language = ref("");
const languages = computed(() => [...new Set(voices.value.map((v) => v.language))].sort());
const available = computed(() =>
  voices.value.filter((v) => !language.value || v.language === language.value),
);
function change() {
  const v = available.value[0];
  if (v) emit("select", v.id);
}
onMounted(() => {
  if (!voices.value.length) void listVoices();
});
</script>
<template>
  <template v-if="voices.length">
    <label
      >{{ t("language")
      }}<select v-model="language" @change="change">
        <option value="">{{ t("studio.all") }}</option>
        <option v-for="lang in languages" :key="lang">{{ lang }}</option>
      </select></label
    >
    <label
      >{{ t("studio.voice")
      }}<select
        :value="localVoice(id, locale)?.id"
        @change="emit('select', ($event.target as HTMLSelectElement).value)"
      >
        <option v-for="v in available" :key="v.id" :value="v.id">
          {{ v.name }} · {{ v.language }}
        </option>
      </select></label
    >
  </template>
  <p v-else role="status">
    {{ t(voiceState === "loading" ? "read.loading" : "studio.unavailable") }}
  </p>
  <button type="button" @click="listVoices">{{ t("studio.reload") }}</button>
</template>
