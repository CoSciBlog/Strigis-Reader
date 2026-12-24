<script setup lang="ts">
import { ArrowDown, ArrowUp, PanelRight, PanelTop } from "@lucide/vue";
import { nextTick, ref } from "vue";
import { useI18n } from "vue-i18n";
import { type MenuArea, menuAreas, menuItems, readerMenu } from "./menu";
import { useReading } from "./profiles";

const { t } = useI18n();
const prefs = useReading();
const editor = ref<HTMLElement>();

async function move(area: MenuArea, index: number, by: -1 | 0 | 1) {
  const menu = prefs.data.menu;
  const [id] = menu[area].splice(index, 1);
  if (!id) return;
  if (by) menu[area].splice(index + by, 0, id);
  else menu[area === "top" ? "side" : "top"].push(id);
  await nextTick();
  const row = editor.value?.querySelector(`[data-action="${id}"]`);
  const button = row?.querySelector<HTMLButtonElement>(`[data-move="${by}"]:enabled`);
  (button ?? row?.querySelector("button:enabled"))?.focus();
}
</script>
<template>
  <div class="menu-editor" ref="editor">
    <p>{{ t("studio.menuHint") }}</p>
    <section v-for="area in menuAreas" :key="area">
      <h3>{{ t(`studio.menuArea.${area}`) }}</h3>
      <div v-for="(id, i) in prefs.data.menu[area]" :key="id" :data-action="id">
        <component :is="menuItems[id].icon" aria-hidden="true" />
        <span>{{ t(menuItems[id].label) }}</span>
        <button
          v-for="by in [-1, 1, 0] as const"
          :key="by"
          type="button"
          :data-move="by"
          :disabled="by === -1 ? i === 0 : by === 1 && i === prefs.data.menu[area].length - 1"
          :title="
            t(
              `studio.menuMove.${by === -1 ? 'up' : by === 1 ? 'down' : area === 'top' ? 'side' : 'top'}`,
              { name: t(menuItems[id].label) },
            )
          "
          @click="move(area, i, by)"
        >
          <component
            :is="
              by === -1 ? ArrowUp : by === 1 ? ArrowDown : area === 'top' ? PanelRight : PanelTop
            "
            aria-hidden="true"
          />
        </button>
      </div>
    </section>
    <button type="button" @click="prefs.data.menu = readerMenu()">
      {{ t("studio.menuReset") }}
    </button>
  </div>
</template>
<style scoped>
.menu-editor {
  display: grid;
  gap: var(--gap);
  min-width: 0;
}
.menu-editor p {
  color: var(--secondary);
}
.menu-editor h3 {
  color: var(--primary);
  font-size: 1em;
  margin-bottom: 0.4rem;
}
.menu-editor [data-action] {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) repeat(3, var(--tap));
  align-items: center;
  border-bottom: 1px solid var(--line);
  padding-block: 0.2rem;
}
.menu-editor span {
  padding-inline: 0.5rem;
  overflow-wrap: anywhere;
}
.menu-editor [data-action] button {
  display: grid;
  place-items: center;
  min-height: var(--tap);
  padding: 0;
  background: transparent;
  border: none;
}
.menu-editor [data-action] button:last-child {
  color: var(--primary);
  background: var(--selected);
}
.menu-editor svg {
  width: 1.15rem;
  height: 1.15rem;
}
</style>
