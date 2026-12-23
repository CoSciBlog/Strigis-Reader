<script setup lang="ts">
import { ChevronFirst, ChevronLast, ChevronLeft, ChevronRight } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";

const props = defineProps<{ index: number; total: number }>();
const emit = defineEmits<{ change: [index: number] }>();
const { t, locale } = useI18n();

// Keep the current page in the middle unless the window reaches an end.
const numbers = computed(() => {
  const start = (radius: number) =>
    Math.max(0, Math.min(props.index - radius, props.total - 2 * radius - 1));
  const first = start(3);
  const compact = start(1);
  return Array.from({ length: Math.min(props.total, 7) }, (_, offset) => {
    const index = first + offset;
    return { index, extra: index < compact || index >= compact + 3 };
  });
});
</script>

<template>
  <nav class="shelf-pages" :aria-label="t('shelf.pagination')">
    <div class="page-buttons">
      <button
        type="button"
        class="chip"
        :disabled="!index"
        :aria-label="t('shelf.firstPage')"
        :title="t('shelf.firstPage')"
        @click="emit('change', 0)"
      >
        <ChevronFirst aria-hidden="true" />
      </button>
      <button
        type="button"
        class="chip"
        :disabled="!index"
        :aria-label="t('shelf.previous')"
        :title="t('shelf.previous')"
        @click="emit('change', index - 1)"
      >
        <ChevronLeft aria-hidden="true" />
      </button>
      <button
        v-for="item in numbers"
        type="button"
        :key="item.index"
        :class="['chip', 'page-number', { extra: item.extra }]"
        :aria-current="item.index === index ? 'page' : undefined"
        :aria-label="t('shelf.pageNumber', { n: item.index + 1 })"
        @click="emit('change', item.index)"
      >
        {{ (item.index + 1).toLocaleString(locale) }}
      </button>
      <button
        type="button"
        class="chip"
        :disabled="index === total - 1"
        :aria-label="t('shelf.next')"
        :title="t('shelf.next')"
        @click="emit('change', index + 1)"
      >
        <ChevronRight aria-hidden="true" />
      </button>
      <button
        type="button"
        class="chip"
        :disabled="index === total - 1"
        :aria-label="t('shelf.lastPage')"
        :title="t('shelf.lastPage')"
        @click="emit('change', total - 1)"
      >
        <ChevronLast aria-hidden="true" />
      </button>
    </div>
    <small>{{
      t("shelf.pageStatus", {
        current: (index + 1).toLocaleString(locale),
        total: total.toLocaleString(locale),
      })
    }}</small>
  </nav>
</template>
