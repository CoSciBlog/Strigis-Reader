<script setup lang="ts">
import { computed } from "vue";
import { useDirectory } from "./directory";
import { useLabels } from "./tools/service";

const props = defineProps<{ direct?: { received: number; total: number; rate: number } }>();
const store = useDirectory();
const received = computed(() => props.direct?.received ?? store.live?.received ?? 0);
const rate = computed(() => props.direct?.rate ?? store.rate);
const { t, bytes } = useLabels();
const eta = computed(() => {
  const total = props.direct?.total ?? store.currentJob?.bytes ?? 0;
  if (!total || !rate.value) return "";
  const seconds = Math.ceil((total - received.value) / rate.value);
  if (seconds <= 0) return "";
  return seconds >= 60 ? `${Math.ceil(seconds / 60)} min` : `${seconds} s`;
});
</script>
<template>
  <span v-if="received"
    >{{ bytes(received)
    }}<template v-if="direct?.total"> / {{ bytes(direct.total) }}</template> ·
    {{ bytes(rate) }}/s
    <template v-if="eta"> · {{ t("transfer.eta", { time: eta }) }}</template></span
  >
  <span v-if="!direct && store.live?.retries">{{
    t("transfer.attempts", { n: store.live.retries })
  }}</span>
</template>
