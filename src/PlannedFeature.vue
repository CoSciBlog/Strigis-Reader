<script setup lang="ts">
import type { Component } from "vue";
import { useI18n } from "vue-i18n";

defineProps<{ area: string; icon: Component }>();
const { t } = useI18n();
</script>
<template>
  <div class="panel empty planned">
    <component :is="icon" aria-hidden="true" />
    <strong>{{ t("planned") }}</strong>
    <p>{{ t(`plans.${area}`) }}</p>
  </div>
</template>
