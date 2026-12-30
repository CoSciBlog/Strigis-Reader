<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { choices, type Field, type Patch, type Profile, ranges } from "./profiles";

const props = defineProps<{ value: Profile; fields: Field[] }>();
const emit = defineEmits<{ change: [patch: Patch] }>();
const { t, te, locale } = useI18n();
function edit(key: Field, event: Event) {
  const el = event.target as HTMLInputElement;
  const v = props.value[key];
  emit("change", {
    [key]:
      typeof v === "boolean" ? el.checked : typeof v === "number" ? Number(el.value) : el.value,
  });
}
function limits(key: Field) {
  return ranges[key as keyof typeof ranges];
}
function options(key: Field) {
  return choices[key as keyof typeof choices];
}
function unit(key: Field) {
  if (
    [
      "top",
      "bottom",
      "left",
      "right",
      "dim",
      "brightness",
      "warmth",
      "size",
      "headingImageSize",
    ].includes(key)
  )
    return "%";
  if (["letter", "word", "paragraph", "indent"].includes(key)) return " em";
  if (key === "zoom" || key === "rate" || key === "pitch") return "×";
  if (key === "rapidSize") return " px";
  return "";
}
</script>
<template>
  <label
    v-for="k in fields"
    :key="k"
    class="adjust"
    :data-tip="te(`tips.fields.${k}`) ? t(`tips.fields.${k}`) : undefined"
  >
    <span>{{ t(`studio.${k}`) }}</span>
    <select v-if="options(k)" :value="value[k]" @change="edit(k, $event)">
      <option v-for="v in options(k)" :value="v" :key="v">{{ t(`studio.${v}`) }}</option>
    </select>
    <input
      v-else-if="typeof value[k] === 'boolean'"
      type="checkbox"
      :checked="!!value[k]"
      @change="edit(k, $event)"
    >
    <template v-else-if="limits(k)">
      <output>{{ value[k].toLocaleString(locale) }}{{ unit(k) }}</output>
      <input
        type="range"
        :aria-label="t(`studio.${k}`)"
        :value="value[k]"
        :min="limits(k)[0]"
        :max="limits(k)[1]"
        :step="limits(k)[2]"
        @input="edit(k, $event)"
      >
    </template>
    <input v-else type="color" :value="value[k]" @input="edit(k, $event)">
  </label>
</template>
