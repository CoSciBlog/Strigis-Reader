<script setup lang="ts">
import { ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import { activity, type MarkPreview } from "./data";

const props = defineProps<{ book?: string; preview?: MarkPreview[] }>();
const { t } = useI18n();
const saved = shallowRef<MarkPreview[]>();
const failed = ref(false);

async function load(event: Event) {
  if (!(event.target as HTMLDetailsElement).open || !props.book) return;
  failed.value = false;
  try {
    saved.value = await activity("marks", { book: props.book });
  } catch {
    failed.value = true;
  }
}
</script>
<template>
  <details @toggle="load">
    <summary>{{ t("journal.marks") }}</summary>
    <p v-if="failed" role="alert">{{ t("journal.error") }}</p>
    <p v-else-if="(preview ?? saved)?.length === 0">{{ t("journal.noBookMarks") }}</p>
    <ul v-else-if="preview ?? saved">
      <li v-for="mark in preview ?? saved" :key="mark.id">
        <strong>{{ t(`journal.${mark.kind}`) }}</strong>
        <span v-if="mark.title"> · {{ mark.title }}</span>
        <blockquote v-if="mark.quote">{{ mark.quote }}</blockquote>
        <p v-if="mark.body">{{ mark.body }}</p>
      </li>
    </ul>
  </details>
</template>
<style scoped>
summary {
  cursor: pointer;
  font-weight: 650;
  color: var(--primary);
  padding-block: 0.75rem;
}
ul {
  padding-inline-start: 1.25rem;
  overflow-wrap: anywhere;
}
blockquote,
p {
  white-space: pre-wrap;
  margin: 0.3rem 0;
}
blockquote {
  color: var(--secondary);
}
</style>
