<script setup lang="ts">
import { ArrowUpRight, Search, X } from "@lucide/vue";
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { useDirectory } from "./directory";
import { categories, pages } from "./navigation";

const { t, locale } = useI18n();
const directory = useDirectory();
const dialog = ref<HTMLDialogElement>();
const field = ref<HTMLInputElement>();
const query = ref("");
const shown = ref(false);
const current = ref(0);
const matches = computed(() => {
  const normalize = (text: string) =>
    text.toLocaleLowerCase(locale.value).normalize("NFD").replace(/\p{M}/gu, "");
  const terms = normalize(query.value.trim()).split(/\s+/);
  const links = [
    ...Object.entries(pages).map(([id, icon]) => ({
      name: t(id),
      group: t("navigation"),
      href: `#${id}`,
      icon,
    })),
    ...directory.libraries.map((l) => ({
      name: l.name,
      group: t("libraries"),
      href: `#libraries/${l.id}`,
      icon: pages.libraries,
    })),
    ...directory.collections.map((c) => ({
      name: c.name,
      group: `${t("collections")} · ${c.libraryName}`,
      href: `#collections/${c.id}`,
      icon: pages.collections,
    })),
    ...Object.entries(categories).map(([id, icon]) => ({
      name: t(id),
      group: t("settings"),
      href: `#settings/${id}`,
      icon,
    })),
  ];
  return links
    .filter(({ name, group }) => {
      const key = normalize(`${name} ${group}`);
      return terms.every((term) => key.includes(term));
    })
    .sort(
      (a, b) =>
        Number(normalize(b.name).startsWith(terms[0] ?? "")) -
        Number(normalize(a.name).startsWith(terms[0] ?? "")),
    );
});
function open() {
  shown.value = true;
  query.value = "";
  current.value = 0;
  dialog.value?.showModal();
  field.value?.focus();
  void reveal();
}
async function reveal() {
  await nextTick();
  dialog.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
}
function move(step: number) {
  const n = matches.value.length;
  current.value = n ? (current.value + step + n) % n : 0;
  void reveal();
}
function choose(index: number) {
  const link = matches.value[index];
  if (!link) return;
  dialog.value?.close();
  location.hash = link.href;
}
function shortcut(event: KeyboardEvent) {
  if (
    !(event.ctrlKey || event.metaKey) ||
    event.altKey ||
    event.shiftKey ||
    event.key.toLowerCase() !== "k" ||
    event.isComposing ||
    document.querySelector("dialog[open]")
  )
    return;
  event.preventDefault();
  open();
}
onMounted(() => window.addEventListener("keydown", shortcut));
onUnmounted(() => window.removeEventListener("keydown", shortcut));
</script>
<template>
  <button
    type="button"
    class="jump"
    :aria-label="t('jump.open')"
    aria-keyshortcuts="Control+k Meta+k"
    aria-haspopup="dialog"
    :title="t('jump.open')"
    @click="open"
  >
    <Search aria-hidden="true" /><span>{{ t("jump.open") }}</span
    ><kbd aria-hidden="true">{{ t("jump.keys") }}</kbd>
  </button>
  <dialog
    ref="dialog"
    class="jump-dialog"
    @close="shown = !!dialog?.open"
    :aria-label="t('jump.open')"
    @click.self="dialog?.close()"
    @keydown.esc.prevent="dialog?.close()"
  >
    <div class="jump-input">
      <Search aria-hidden="true" />
      <input
        ref="field"
        v-model="query"
        type="text"
        autofocus
        autocomplete="off"
        spellcheck="false"
        role="combobox"
        aria-expanded="true"
        aria-autocomplete="list"
        aria-controls="jump-list"
        :aria-activedescendant="shown && matches.length ? `jump-${current}` : undefined"
        :aria-label="t('jump.hint')"
        :placeholder="t('jump.hint')"
        @input="
          current = 0;
          reveal();
        "
        @keydown.down.prevent="move(1)"
        @keydown.up.prevent="move(-1)"
        @keydown.enter.prevent="!$event.isComposing && choose(current)"
      >
      <button class="nav-toggle" type="button" :aria-label="t('close')" @click="dialog?.close()">
        <X aria-hidden="true" />
      </button>
    </div>
    <div v-if="shown" role="listbox" id="jump-list" :aria-label="t('jump.open')">
      <div
        v-for="(link, index) in matches"
        :key="link.href"
        :id="`jump-${index}`"
        role="option"
        tabindex="-1"
        @keydown.enter.prevent="choose(index)"
        :aria-selected="index === current"
        @mousedown.prevent
        @click="choose(index)"
      >
        <component :is="link.icon" aria-hidden="true" />
        <div><strong>{{ link.name }}</strong><small>{{ link.group }}</small></div>
        <ArrowUpRight aria-hidden="true" />
      </div>
    </div>
    <p v-if="shown && !matches.length" role="status">{{ t("jump.empty") }}</p>
  </dialog>
</template>
<style scoped>
.jump,
.jump-input,
[role="option"] {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
.jump {
  min-height: var(--tap);
  min-width: var(--tap);
  justify-content: center;
  padding: 0.35rem 0.7rem;
  font-size: 0.9rem;
  font-weight: 550;
  color: var(--secondary);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--surface);
  box-shadow: var(--lift);
}
.jump:hover {
  color: var(--primary);
  border-color: currentColor;
}
.jump svg {
  width: 1.15rem;
}
kbd {
  font: inherit;
  font-size: 0.78rem;
  padding: 0.1rem 0.35rem;
  border: 1px solid var(--line);
  border-radius: 0.32rem;
  background: var(--background);
}
.jump-dialog {
  width: min(36rem, 94%);
  padding: 0;
  max-height: 85dvh;
  margin: min(12dvh, 6rem) auto auto;
}
.jump-input {
  padding: 0.6rem 0.65rem 0.6rem 1rem;
  border-bottom: 1px solid var(--line);
  color: var(--secondary);
}
.jump-input:focus-within {
  border-color: var(--primary);
  box-shadow: inset 0 -1px var(--primary);
}
.jump-input input {
  min-width: 0;
  flex: 1;
  background: none;
  color: var(--ink);
  border: none;
  outline: none;
  height: var(--tap);
}
#jump-list {
  max-height: 55dvh;
  overflow: auto;
  overscroll-behavior: contain;
  padding: 0.45rem;
}
[role="option"] {
  padding: 0.55rem 0.8rem;
  border-radius: var(--radius);
  cursor: pointer;
  line-height: 1.3;
}
[role="option"] div {
  flex: 1;
  min-width: 0;
}
[role="option"] small {
  color: var(--secondary);
  display: block;
  margin-top: 0.14rem;
}
[role="option"] strong {
  font-weight: 600;
}
[role="option"] svg {
  color: var(--primary);
}
[role="option"]:hover {
  background: var(--panel);
}
[role="option"][aria-selected="true"] {
  background: var(--selected);
  box-shadow: inset 3px 0 var(--primary);
}
[role="option"]:not([aria-selected="true"], :hover) svg:last-child {
  visibility: hidden;
}
p {
  text-align: center;
  color: var(--secondary);
  padding: 1rem 1rem 2rem;
}
@container content (width < 44rem) {
  .jump span,
  .jump kbd {
    display: none;
  }
  .jump {
    padding: 0;
  }
}
</style>
