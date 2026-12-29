<script setup lang="ts">
import {
  CaseSensitive,
  Highlighter,
  Pause,
  Play,
  Settings2,
  SkipBack,
  SkipForward,
  Square,
  X,
} from "@lucide/vue";
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { type Cue, cueIndex, cues, delay, recognition } from "./cues";
import { listVoices, localVoice, Speaker, voiceState, voices, warn } from "./device";
import type { Engine } from "./engine";
import { type Patch, type Profile, rapidFields, visualSeconds } from "./profiles";
import RapidVisual from "./RapidVisual.vue";
import Fields from "./ReaderFields.vue";
import VoiceSettings from "./VoiceSettings.vue";

const props = defineProps<{
  rapid: boolean;
  engine: Engine;
  start: number;
  section: number;
  profile: Profile;
  turn: (n: number) => Promise<boolean>;
  guide: (item: Cue) => boolean;
}>();
const emit = defineEmits<{ quit: []; change: [patch: Patch] }>();
const { t, locale } = useI18n();
const presentation = computed(() => (props.rapid ? props.profile.rapidMode : "speech"));
const inText = computed(() => presentation.value === "inText");
const modes = { flash: CaseSensitive, inText: Highlighter };
const speaker = new Speaker(props.engine.source.info.token);
const items = shallowRef<Cue[]>([]);
const i = ref(0);
const visualKey = ref(0);
const current = computed(() => items.value[i.value]);
const parts = computed(() => recognition(current.value?.text ?? "", locale.value));
const playing = ref(false),
  settings = ref(false),
  failed = ref(false),
  ended = ref(false);
const ready = computed(() => current.value && (props.rapid || voices.value.length));
const total = props.engine.active.sections.length;
const percent = computed(() =>
  ((props.section + (i.value + 1) / Math.max(items.value.length, 1)) / total).toLocaleString(
    locale.value,
    { style: "percent", maximumFractionDigits: 1 },
  ),
);
let job = 0,
  timer: number | undefined,
  sleep: number | undefined,
  watchdog: number | undefined;
let read: AbortController | undefined;
function pause() {
  job++;
  playing.value = false;
  clearTimeout(timer);
  clearTimeout(sleep);
  clearTimeout(watchdog);
  if (!props.rapid) speaker.stop();
}
function problem() {
  pause();
  failed.value = true;
  warn(!props.rapid);
}
function select(index: number) {
  i.value = index;
  ended.value = false;
  const item = current.value;
  if (item?.visual) {
    visualKey.value++;
    if (playing.value && !visualSeconds[props.profile.visualTiming]) pause();
  }
  return item ? props.guide(item) : false;
}
function visualReady() {
  // Start the full viewing interval only after the bitmap has been decoded.
  if (!playing.value) return;
  const id = job;
  timer = window.setTimeout(() => {
    if (playing.value && id === job) void step(1, id);
  }, 1000 * visualSeconds[props.profile.visualTiming]);
}
function visualFailed() {
  pause();
  props.engine.failures++;
}
async function load(offset: number) {
  read?.abort();
  const controller = new AbortController();
  read = controller;
  try {
    const blocks = await props.engine.blocks(props.section, controller.signal);
    if (controller.signal.aborted) return;
    items.value = cues(blocks, presentation.value, props.profile.group, locale.value);
    if (!items.value.length) throw Error("empty");
    failed.value = false;
    select(cueIndex(items.value, offset));
  } catch {
    if (!controller.signal.aborted) problem();
  }
}
async function step(by: number, id: number) {
  const next = i.value + by;
  let pageTurn = false;
  if (next >= 0 && next < items.value.length) pageTurn = select(next);
  else if (
    (!playing.value || props.profile.advance) &&
    props.section + by >= 0 &&
    props.section + by < total
  ) {
    if (!(await props.turn(props.section + by)) || id !== job) {
      if (job === id) pause();
      return;
    }
    await load(by > 0 ? 0 : Infinity);
    // A new section replaces the sheet, even when both words are in column zero.
    pageTurn = true;
  } else {
    if (by > 0) ended.value = true;
    pause();
  }
  if (playing.value && id === job) void playOne(id, pageTurn);
}
async function playOne(id: number, pageTurn = false) {
  const item = current.value;
  if (!item || item.visual || !playing.value || job !== id) return;
  if (props.rapid) {
    timer = window.setTimeout(() => void step(1, id), delay(item, props.profile, pageTurn));
    return;
  }
  const voice = localVoice(props.profile.voice, locale.value);
  if (!voice) {
    problem();
    return;
  }
  try {
    watchdog = window.setTimeout(problem, 180000);
    await speaker.speak(item.text, voice.id, props.profile);
    if (job !== id) return;
    clearTimeout(watchdog);
    await step(1, id);
  } catch {
    if (job === id) problem();
  }
}
function play() {
  if (playing.value) {
    pause();
    return;
  }
  if (!ready.value) return;
  const restart = ended.value;
  failed.value = false;
  settings.value = false;
  playing.value = true;
  if (!props.rapid && props.profile.sleep)
    sleep = window.setTimeout(pause, 60000 * props.profile.sleep);
  const id = ++job;
  if (restart) select(0);
  else if (current.value?.visual) {
    void step(1, id);
    return;
  }
  void playOne(id);
}
function skip(by: number) {
  pause();
  void step(by, job);
}
function stop() {
  pause();
  emit("quit");
}
function hidden() {
  if (document.hidden) pause();
}
function key(e: KeyboardEvent) {
  if (
    e.target instanceof HTMLInputElement ||
    e.target instanceof HTMLSelectElement ||
    e.ctrlKey ||
    e.altKey ||
    e.metaKey
  )
    return;
  if (e.code === "Space" && !(e.target instanceof HTMLButtonElement)) {
    e.preventDefault();
    play();
  } else if (e.code === "ArrowRight") skip(1);
  else if (e.code === "ArrowLeft") skip(-1);
}
watch([presentation, () => props.profile.group], () => {
  if (!props.rapid) return;
  pause();
  void load(current.value?.offset ?? props.start);
});
onMounted(() => {
  window.addEventListener("keydown", key);
  document.addEventListener("visibilitychange", hidden);
  if (!props.rapid && !voices.value.length) void listVoices();
  void load(props.start);
});
onUnmounted(() => {
  window.removeEventListener("keydown", key);
  read?.abort();
  pause();
  speaker.close();
  document.removeEventListener("visibilitychange", hidden);
});
</script>
<template>
  <div
    class="player"
    :class="{ rapid: presentation === 'flash', 'in-text': inText }"
    :style="
      presentation === 'flash' ? { background: profile.rapidPaper, color: profile.rapidInk } : {}
    "
  >
    <div class="transport">
      <fieldset v-if="rapid" class="rapid-modes" :aria-label="t('studio.rapidMode')">
        <button
          v-for="(icon, id) in modes"
          :key="id"
          type="button"
          :aria-pressed="presentation === id"
          @click="emit('change', { rapidMode: id })"
        >
          <component :is="icon" />{{ t(`studio.${id}`) }}
        </button>
      </fieldset>
      <strong v-else>{{ t("speech") }}</strong>
      <small v-if="!inText"
        >{{ (i + 1).toLocaleString(locale) }} / {{ items.length.toLocaleString(locale) }} ·
        {{ percent }}</small
      >
      <button
        type="button"
        :aria-label="t('studio.configure')"
        @click="
          pause();
          settings = !settings;
        "
      >
        <Settings2 />
      </button>
      <button type="button" :aria-label="t('close')" @click="stop"><X /></button>
    </div>
    <div class="studio player-settings" v-if="settings">
      <template v-if="!rapid"
        ><VoiceSettings :id="profile.voice" @select="emit('change', { voice: $event })" />
        <Fields
          :value="profile"
          :fields="['rate', 'pitch', 'sleep', 'advance']"
          @change="emit('change', $event)"
        /></template
      >
      <Fields
        v-else
        :value="profile"
        :fields="rapidFields(profile)"
        @change="emit('change', $event)"
      />
    </div>
    <template v-else>
      <template v-if="current?.visual">
        <RapidVisual
          :key="visualKey"
          :visual="current.visual"
          :source="engine.source"
          @ready="visualReady"
          @failure="visualFailed"
        />
        <small class="visual-status" role="status">{{
          playing
            ? t("studio.visualAuto", { duration: t(`studio.${profile.visualTiming}`) })
            : t("studio.visualPaused")
        }}</small>
      </template>
      <div
        v-else-if="presentation === 'flash'"
        class="flash"
        :style="{ fontSize: `${profile.rapidSize}px` }"
      >
        <span
          >{{ parts[0] }}<b :style="{ color: profile.pivot }">{{ parts[1] }}</b>{{ parts[2] }}</span
        >
      </div>
      <p v-else-if="!rapid && voiceState === 'unavailable'" role="status">
        {{ t("studio.unavailable") }}
      </p>
      <p v-else-if="!rapid" class="sentence">{{ current?.text }}</p>
      <p v-if="failed" role="alert">
        {{ t(rapid ? "read.errors.invalid" : "studio.speechError") }}
      </p>
      <div class="transport">
        <button type="button" :aria-label="t('studio.earlier')" @click="skip(-1)">
          <SkipBack />
        </button>
        <button
          type="button"
          class="play"
          :disabled="!ready"
          :aria-label="t(playing ? 'studio.pause' : 'studio.play')"
          @click="play"
        >
          <Pause v-if="playing" /><Play v-else />
        </button>
        <button type="button" :aria-label="t('studio.later')" @click="skip(1)">
          <SkipForward />
        </button>
        <button type="button" :aria-label="t('studio.stop')" @click="stop"><Square /></button>
      </div>
      <label v-if="rapid" class="rate"
        ><small v-if="inText">{{ percent }}</small>{{ profile.wpm }} {{ t("studio.unit")
        }}<input
          type="range"
          :aria-label="t('studio.wpm')"
          min="60"
          max="1000"
          step="10"
          :value="profile.wpm"
          @input="emit('change', { wpm: Number(($event.target as HTMLInputElement).value) })"
        ></label
      >
    </template>
  </div>
</template>
