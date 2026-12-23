<script setup lang="ts">
import { ArrowLeft, ChevronRight } from "@lucide/vue";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import About from "./AboutView.vue";
import AccentPicker from "./AccentPicker.vue";
import Choice from "./ChoiceGroup.vue";
import DeveloperSwitch from "./diagnostics/DeveloperSwitch.vue";
import { lazyView } from "./lazyView";
import { languageNames } from "./messages";
import { type Category, categories } from "./navigation";
import Planned from "./PlannedFeature.vue";
import { cardWidths, densities, startPages, themes, usePreferences } from "./preferences";
import UpdatePanel from "./UpdatePanel.vue";

const Diagnostics = lazyView(() => import("./DiagnosticsView.vue"));
const Studio = lazyView(() => import("./reader/ReaderStudio.vue"));
const BackupView = lazyView(() => import("./tools/BackupView.vue"));
const StorageView = lazyView(() => import("./tools/StorageView.vue"));
const SyncView = lazyView(() => import("./sync/SyncView.vue"));

const props = defineProps<{ category: Category | null }>();
const selected = computed(() => props.category ?? "general");
const { t, locale } = useI18n();
const prefs = usePreferences();
const confirm = ref<HTMLDialogElement>();
const percentage = computed(() =>
  new Intl.NumberFormat(locale.value, { style: "percent" }).format(prefs.settings.fontSize / 100),
);
</script>
<template>
  <div class="settings" :class="{ drilled: category }">
    <nav class="categories panel" :aria-label="t('settings')">
      <a
        v-for="(icon, id) in categories"
        :key="id"
        class="destination"
        :href="`#settings/${id}`"
        :aria-current="id === selected ? 'page' : undefined"
      >
        <component :is="icon" aria-hidden="true" />{{ t(id)
        }}<ChevronRight class="arrow" aria-hidden="true" />
      </a>
    </nav>
    <section class="detail">
      <a class="back" href="#settings"><ArrowLeft aria-hidden="true" />{{ t("back") }}</a>
      <h2>{{ t(selected) }}</h2>
      <div class="panel options" v-if="selected === 'general'">
        <label class="row">
          <strong>{{ t("language") }}</strong>
          <select v-model="prefs.settings.language">
            <option value="auto">{{ t("auto") }}</option>
            <option v-for="(name, code) in languageNames" :key="code" :lang="code" :value="code">
              {{ name }}
            </option>
          </select>
        </label>
        <label class="row">
          <strong>{{ t("start") }}</strong>
          <select v-model="prefs.settings.start">
            <option v-for="id in startPages" :key="id" :value="id">{{ t(id) }}</option>
          </select>
        </label>
        <label class="row">
          <strong>{{ t("card.resolution") }}</strong>
          <select v-model.number="prefs.cardWidth">
            <option v-for="width in cardWidths" :key="width" :value="width">
              {{ width }} × {{ width * 1.25 }} px
            </option>
          </select>
        </label>
        <UpdatePanel />
      </div>
      <div v-else-if="selected === 'appearance'" class="panel options">
        <Choice label="theme" :choices="themes" v-model="prefs.settings.theme" />
        <AccentPicker />
        <Choice label="density" :choices="densities" v-model="prefs.settings.density" />
      </div>
      <div v-else-if="selected === 'accessibility'" class="panel options">
        <label class="row">
          <strong>{{ t("fontSize") }}</strong>
          <span class="scale"
            ><input
              type="range"
              min="85"
              max="150"
              step="5"
              v-model.number="prefs.settings.fontSize"
              :aria-valuetext="percentage"
            >{{ percentage }}</span
          >
        </label>
        <label class="row"
          ><strong>{{ t("highContrast") }}</strong><input
            type="checkbox"
            v-model="prefs.settings.highContrast"
          ></label
        >
        <label class="row"
          ><strong>{{ t("reducedMotion") }}</strong><input
            type="checkbox"
            v-model="prefs.settings.reducedMotion"
          ></label
        >
      </div>
      <BackupView v-else-if="selected === 'backup'" />
      <StorageView v-else-if="selected === 'storage'" />
      <div class="panel options" v-else-if="selected === 'privacy'">
        <p>{{ t(`${selected}Text`) }}</p>
        <a class="action" href="#settings/developer">{{ t("diagnostics") }}</a>
      </div>
      <div class="panel options" v-else-if="selected === 'advanced'">
        <DeveloperSwitch />
        <button type="button" class="action" @click="confirm?.showModal()">{{ t("reset") }}</button>
        <dialog ref="confirm" aria-labelledby="confirmation">
          <h3 id="confirmation">{{ t("resetQuestion") }}</h3>
          <form method="dialog" class="row">
            <button type="submit">{{ t("cancel") }}</button>
            <button type="submit" class="action" @click="prefs.reset()">{{ t("reset") }}</button>
          </form>
        </dialog>
      </div>
      <Diagnostics v-else-if="selected === 'developer'" />
      <SyncView v-else-if="selected === 'sync'" />
      <div v-else-if="selected === 'library'" class="panel options">
        <p>{{ t("shelf.copyHint") }}</p>
        <a class="action" href="#libraries">{{ t("shelf.config") }}</a>
      </div>
      <Studio
        v-else-if="['reader', 'controls', 'speech'].includes(selected)"
        :key="selected"
        class="panel"
        :section="selected === 'controls' || selected === 'speech' ? selected : undefined"
      />
      <About v-else-if="selected === 'licenses'" />
      <Planned v-else :area="selected" :icon="categories[selected]" />
    </section>
  </div>
</template>
