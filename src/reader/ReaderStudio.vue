<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { android } from "./device";
import { fontReady, localFont } from "./font";
import {
  formats,
  type Patch,
  rapidFields,
  resolveProfile,
  themes,
  typography,
  useReading,
} from "./profiles";
import Controls from "./ReaderControls.vue";
import Fields from "./ReaderFields.vue";
import ReaderTabs, { type ReaderTab } from "./ReaderTabs.vue";
import VoiceSettings from "./VoiceSettings.vue";
import WidgetEditor from "./WidgetEditor.vue";
import "./studio.css";

const props = defineProps<{ book?: string; format?: string; section?: "controls" | "speech" }>();
const prefs = useReading();
const { t } = useI18n();
const tab = ref<ReaderTab>(props.section ?? "layout");
const scope = ref(props.book ? `book-${props.book}` : "global");
const scopes = [
  "global",
  ...(props.format ? [props.format] : formats),
  ...(props.book ? [`book-${props.book}`] : []),
];
const current = computed(() => (scope.value.startsWith("book-") ? props.format : scope.value));
const fixed = computed(() => current.value === "CBZ" || current.value === "PDF");
const both = computed(() => scope.value === "global" && !props.book);
const text = computed(() => (props.format ? !["CBZ", "PDF"].includes(props.format) : !fixed.value));
const profile = computed(() =>
  resolveProfile(
    prefs.data,
    scope.value === "global" ? "" : current.value,
    scope.value.startsWith("book-") ? scope.value : "",
  ),
);
const tabs = computed(() => {
  if (props.section) return [];
  const result: ReaderTab[] = ["layout"];
  if (text.value) result.push("type", "colors");
  result.push("display", "widgets", "controls");
  if (text.value) result.push("speech", "rapid");
  result.push("saved");
  return result;
});
watch(tabs, (available) => {
  if (available.length && !available.includes(tab.value)) tab.value = "layout";
});
const name = ref("");
const preview = ref<HTMLElement>();
const scrollable = ref(false);
watch(
  preview,
  (el, _, cleanup) => {
    scrollable.value = false;
    if (!el) return;
    const observer = new ResizeObserver(() => {
      scrollable.value = el.scrollHeight > el.clientHeight;
    });
    observer.observe(el);
    if (el.firstElementChild) observer.observe(el.firstElementChild);
    cleanup(() => observer.disconnect());
  },
  { flush: "post" },
);
const flowModes = ["paged", "scroll"];
const fixedModes = ["single", "spread", "scroll"];
const failed = ref(false);
function edit(patch: Patch) {
  prefs.change(scope.value, patch);
}
function save() {
  if (!name.value.trim()) return;
  prefs.save(name.value.trim(), profile.value);
  name.value = "";
}
async function font(file?: File | null) {
  try {
    failed.value = false;
    await localFont(file);
    if (file !== undefined) edit({ family: file ? "imported" : "serif" });
  } catch {
    failed.value = true;
  }
}
watch(
  () => [profile.value.family, tab.value],
  () => {
    if (profile.value.family === "imported" || tab.value === "type") void font();
  },
  { immediate: true },
);
</script>
<template>
  <div class="studio">
    <p role="alert" v-if="prefs.issue">{{ t(prefs.issue) }}</p>
    <ReaderTabs v-model="tab" :tabs="tabs">
      <Controls v-if="tab === 'controls'" />
      <WidgetEditor v-else-if="tab === 'widgets'" />
      <template v-else>
        <label v-if="!section" :data-tip="t('tips.scope')"
          >{{ t("studio.scope")
          }}<select v-model="scope">
            <option v-for="v in scopes" :value="v" :key="v">
              {{
                v === "global" ? t("studio.global") : v.startsWith("book-") ? t("studio.book") : v
              }}
            </option>
          </select></label
        >
        <section
          v-if="text && ['layout', 'type', 'colors', 'display'].includes(tab)"
          ref="preview"
          class="type-preview"
          :aria-label="t('studio.textPreview')"
          :tabindex="scrollable ? 0 : undefined"
          :style="{
            ...typography(profile),
            filter: `brightness(${(profile.brightness * (100 - profile.dim)) / 100}%)`,
            '--amber': profile.warmth / 300,
          }"
          :dir="profile.rtl ? 'rtl' : 'ltr'"
        >
          <p>{{ t("studio.example") }} <mark>{{ t("studio.sample") }}</mark></p>
        </section>
        <template v-if="tab === 'layout'">
          <label v-if="text"
            >{{ both ? t("studio.textMode") : t("read.mode")
            }}<select
              :value="profile.flow"
              @change="
                edit({ flow: ($event.target as HTMLSelectElement).value as 'paged' | 'scroll' })
              "
            >
              <option v-for="v in flowModes" :key="v" :value="v">{{ t(`read.${v}`) }}</option>
            </select></label
          >
          <label v-if="!text || both"
            >{{ both ? t("studio.pageMode") : t("read.mode")
            }}<select
              :value="profile.fixed"
              @change="
                edit({
                  fixed: ($event.target as HTMLSelectElement).value as
                    | 'single'
                    | 'spread'
                    | 'scroll',
                })
              "
            >
              <option v-for="v in fixedModes" :key="v" :value="v">{{ t(`read.${v}`) }}</option>
            </select></label
          >
          <label
            >{{ t("read.direction")
            }}<select
              :value="String(profile.rtl)"
              @change="edit({ rtl: ($event.target as HTMLSelectElement).value === 'true' })"
            >
              <option value="false">{{ t("read.ltr") }}</option>
              <option value="true">{{ t(text ? "read.rtl" : "read.manga") }}</option>
            </select></label
          >
          <Fields :value="profile" :fields="text ? ['size'] : []" @change="edit" />
          <Fields v-if="!text || both" :value="profile" :fields="['fit', 'zoom']" @change="edit" />
          <Fields
            v-if="(props.format ?? current) === 'EPUB' || both"
            :value="profile"
            :fields="['ignoreBookCss', 'headingImageSize', 'fitImages']"
            @change="edit"
          />
          <Fields
            v-if="['EPUB', 'CBZ'].includes(props.format ?? current ?? '') || both"
            :value="profile"
            :fields="['enlargeImages']"
            @change="edit"
          />
          <Fields :value="profile" :fields="['transition']" @change="edit" />
        </template>
        <template v-if="tab === 'type'">
          <Fields
            :value="profile"
            :fields="[
              'family',
              'size',
              'weight',
              'line',
              'letter',
              'word',
              'paragraph',
              'indent',
              'align',
              'hyphen',
              'left',
              'right',
              'top',
              'bottom',
            ]"
            @change="edit"
          />
          <p>{{ t("studio.fontHint") }}</p>
          <label
            >{{ t("studio.import")
            }}<input
              type="file"
              accept=".ttf,.otf"
              @change="font(($event.target as HTMLInputElement).files?.[0])"
            ></label
          >
          <button type="button" v-if="fontReady" @click="font(null)">
            {{ t("studio.removeFont") }}
          </button>
          <p v-if="failed || (!fontReady && profile.family === 'imported')" role="alert">
            {{ t("studio.badFont") }}
          </p>
        </template>
        <template v-if="tab === 'colors'">
          <div class="themes">
            <button
              v-for="(v, k) in themes"
              type="button"
              :key="k"
              :style="{ background: v.paper, color: v.ink }"
              @click="edit(v)"
            >
              {{ t(`studio.${k}`) }}
            </button>
          </div>
          <Fields :value="profile" :fields="['paper', 'ink', 'mark']" @change="edit" />
        </template>
        <template v-if="tab === 'display'">
          <Fields :value="profile" :fields="['screenMode']" @change="edit" />
          <Fields
            v-if="android"
            :value="profile"
            :fields="['systemBarsWithMenus']"
            @change="edit"
          />
          <Fields
            :value="profile"
            :fields="['brightness', 'dim', 'warmth', 'awake']"
            @change="edit"
          />
          <Fields v-if="android" :value="profile" :fields="['orientation']" @change="edit" />
          <p>{{ t("studio.displayHint") }}</p>
        </template>
        <template v-if="tab === 'speech'">
          <VoiceSettings :id="profile.voice" @select="edit({ voice: $event })" />
          <Fields :value="profile" :fields="['rate', 'pitch', 'sleep', 'advance']" @change="edit" />
        </template>
        <Fields
          v-if="tab === 'rapid'"
          :value="profile"
          :fields="['rapidMode', ...rapidFields(profile)]"
          @change="edit"
        />
        <template v-if="tab === 'saved'">
          <form @submit.prevent="save">
            <input
              type="text"
              required
              v-model="name"
              maxlength="50"
              :placeholder="t('studio.name')"
              :aria-label="t('studio.name')"
            ><button type="submit">{{ t("studio.save") }}</button>
          </form>
          <div class="adjust" v-for="(entry, i) in prefs.data.saved" :key="entry.name">
            <button type="button" @click="edit(entry.profile)">{{ entry.name }}</button
            ><button type="button" @click="prefs.data.saved.splice(i, 1)">
              {{ t("studio.delete") }}
            </button>
          </div>
        </template>
        <button
          v-if="tab === 'saved' || section"
          type="button"
          @click="delete prefs.data.layers[scope]"
        >
          {{ t("studio.inherit") }}
        </button>
      </template>
    </ReaderTabs>
  </div>
</template>
