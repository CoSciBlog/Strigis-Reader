<script setup lang="ts" generic="T extends string">
import { useI18n } from "vue-i18n";

defineProps<{ label: string; choices: readonly T[] }>();
const model = defineModel<T>({ required: true });
const { t } = useI18n();
</script>
<template>
  <div class="row">
    <strong :id="label">{{ t(label) }}</strong>
    <div role="radiogroup" :aria-labelledby="label" class="choices">
      <label v-for="value in choices" :key="value">
        <input type="radio" :name="label" :value="value" v-model="model">
        {{ t(value) }}
      </label>
    </div>
  </div>
</template>
