<script setup lang="ts">
import { EllipsisVertical } from "@lucide/vue";
import { type Component, nextTick, ref, useId, watch } from "vue";
import { useI18n } from "vue-i18n";

export interface MenuAction {
  icon: Component;
  label: string;
  description?: string;
  run: () => void;
  divider?: boolean;
  disabled?: boolean;
  count?: number;
}
const props = defineProps<{ name: string; busy?: boolean; actions: MenuAction[] }>();
const { t } = useI18n();
const trigger = ref<HTMLButtonElement>();
const menu = ref<HTMLElement>();
const id = useId();
const expanded = ref(false);
const above = ref(false);
const height = ref(0);
function focusItem(index: number) {
  const items = menu.value?.querySelectorAll("button");
  if (items) items[(index + items.length) % items.length]?.focus();
}
function move(step: number) {
  const items: Element[] = Array.from(menu.value?.querySelectorAll("button") ?? []);
  focusItem(items.indexOf(document.activeElement ?? document.body) + step);
}
async function open(index = 0) {
  if (!trigger.value) return;
  const rect = trigger.value.getBoundingClientRect();
  const tabs = document.querySelector(".bottom")?.getBoundingClientRect();
  const below = (tabs?.height ? tabs.top : window.innerHeight) - rect.bottom;
  above.value = rect.top > below;
  height.value = Math.max(below, rect.top) - 12;
  expanded.value = true;
  await nextTick();
  // Keep the first column’s popup inside the content area, clear of the sidebar.
  const panel = menu.value;
  if (!panel) return;
  const left = panel.getBoundingClientRect().left;
  const edge = Math.max(8, panel.closest(".catalog")?.getBoundingClientRect().left ?? 0);
  if (left < edge) panel.style.right = `${left - edge}px`;
  focusItem(index);
}
function close() {
  expanded.value = false;
  trigger.value?.focus({ preventScroll: true });
}
function activate(action: MenuAction) {
  if (action.disabled) return;
  close();
  action.run();
}
function leave(event: FocusEvent) {
  if (!(event.currentTarget as HTMLElement).contains(event.relatedTarget as Node | null)) {
    expanded.value = false;
  }
}
watch(
  () => props.busy,
  () => {
    expanded.value = false;
  },
);
</script>
<template>
  <div class="action-menu" @focusout="leave">
    <button
      ref="trigger"
      class="chip"
      type="button"
      :disabled="busy"
      :aria-label="t('shelf.actionsFor', { name: props.name })"
      :title="t('shelf.actionsFor', { name: props.name })"
      aria-haspopup="menu"
      :aria-expanded="expanded"
      :aria-controls="expanded ? id : undefined"
      @click="expanded ? close() : open()"
      @keydown.down.prevent="open()"
      @keydown.up.prevent="open(-1)"
    >
      <EllipsisVertical aria-hidden="true" />
    </button>
    <div
      v-if="expanded"
      ref="menu"
      :id="id"
      role="menu"
      :aria-label="name"
      :class="{ above }"
      :style="{ maxHeight: `${height}px` }"
      @keydown.down.prevent="move(1)"
      @keydown.up.prevent="move(-1)"
      @keydown.home.prevent="focusItem(0)"
      @keydown.end.prevent="focusItem(-1)"
      @keydown.esc.stop="close"
    >
      <button
        v-for="action in actions"
        :key="action.label"
        type="button"
        role="menuitem"
        tabindex="-1"
        :class="{ divider: action.divider }"
        :aria-label="action.description ? t(action.label) : undefined"
        :aria-description="action.description ? t(action.description) : undefined"
        :aria-disabled="action.disabled || undefined"
        @click="activate(action)"
      >
        <component :is="action.icon" aria-hidden="true" />
        <span>
          {{ t(action.label) }}<template v-if="action.count"> ({{ action.count }})</template>
          <small v-if="action.description">{{ t(action.description) }}</small>
        </span>
      </button>
    </div>
  </div>
</template>
<style scoped>
.action-menu {
  position: relative;
}
[role="menu"] {
  position: absolute;
  right: 0;
  top: calc(100% + 0.3rem);
  z-index: 3;
  width: max-content;
  max-width: min(21rem, 80vw, 100cqw);
  overflow: auto;
  overscroll-behavior: contain;
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 0.35rem;
}
[role="menu"].above {
  top: auto;
  bottom: calc(100% + 0.3rem);
}
[role="menuitem"] {
  display: flex;
  align-items: center;
  text-align: left;
  min-height: var(--tap);
  width: 100%;
  gap: 0.6rem;
  padding: 0.45rem 0.65rem;
  border-radius: calc(var(--radius) * 0.7);
  outline-offset: -2px;
}
[role="menuitem"] svg {
  flex: none;
}
[role="menuitem"] small {
  display: block;
  margin-top: 0.15rem;
  max-width: 24ch;
  color: var(--secondary);
  line-height: 1.35;
}
[role="menuitem"][aria-disabled="true"] {
  cursor: default;
  color: var(--secondary);
}
.divider {
  position: relative;
}
.divider::before {
  content: "";
  position: absolute;
  inset: 0 0.3rem auto;
  border-top: 1px solid var(--line);
}
[role="menuitem"]:hover,
[role="menuitem"]:focus-visible {
  background: var(--selected);
}
</style>
