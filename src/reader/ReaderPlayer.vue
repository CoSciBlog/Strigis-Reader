<script setup lang="ts">
import { Pause, Play, Settings2, SkipBack, SkipForward, Square, X } from "@lucide/vue";
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { type Cue, cueIndex, cues, delay, recognition } from "./cues";
import { listVoices, localVoice, Speaker, voiceState, voices, warn } from "./device";
import type { Engine } from "./engine";
import type { Patch, Profile } from "./profiles";
import Fields from "./ReaderFields.vue";
import VoiceSettings from "./VoiceSettings.vue";

const props = defineProps<{
  rapid: boolean;
  engine: Engine;
  start: number;
  section: number;
  profile: Profile;
  turn: (n: number) => Promise<boolean>;
}>();
const emit = defineEmits<{ position: [item: Cue]; quit: []; change: [patch: Patch] }>();
const { t, locale } = useI18n();
const speaker = new Speaker(props.engine.source.info.token);
const items = shallowRef<Cue[]>([]);
const i = ref(0);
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
  if (item) emit("position", item);
}
async function load(offset: number) {
  read?.abort();
  const controller = new AbortController();
  read = controller;
  try {
    const blocks = await props.engine.blocks(props.section, controller.signal);
    if (controller.signal.aborted) return;
    items.value = cues(blocks, props.rapid, props.profile.group, locale.value);
    if (!items.value.length) throw Error("empty");
    select(cueIndex(items.value, offset));
  } catch {
    if (!controller.signal.aborted) problem();
  }
}
async function step(by: number, id: number) {
  const next = i.value + by;
  if (next >= 0 && next < items.value.length) select(next);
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
  } else {
    if (by > 0) ended.value = true;
    pause();
  }
  if (playing.value && id === job) void playOne(id);
}
async function playOne(id: number) {
  const item = current.value;
  if (!item || !playing.value || job !== id) return;
  if (props.rapid) {
    timer = window.setTimeout(() => void step(1, id), delay(item, props.profile));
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
  if (ended.value) select(0);
  failed.value = false;
  settings.value = false;
  playing.value = true;
  if (!props.rapid && props.profile.sleep)
    sleep = window.setTimeout(pause, 60000 * props.profile.sleep);
  void playOne(++job);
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
watch(
  () => props.profile.group,
  () => {
    if (props.rapid) void load(current.value?.offset ?? 0);
  },
);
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
    :class="{ rapid }"
    :style="rapid ? { background: profile.rapidPaper, color: profile.rapidInk } : {}"
  >
    <div class="transport">
      <strong>{{ t(rapid ? "studio.rapid" : "speech") }}</strong>
      <small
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
        :fields="[
          'wpm',
          'group',
          'sentence',
          'paragraphPause',
          'rapidSize',
          'rapidPaper',
          'rapidInk',
          'pivot',
          'advance',
        ]"
        @change="emit('change', $event)"
      />
    </div>
    <template v-else>
      <div v-if="rapid" class="flash" :style="{ fontSize: `${profile.rapidSize}px` }">
        <span
          >{{ parts[0] }}<b :style="{ color: profile.pivot }">{{ parts[1] }}</b>{{ parts[2] }}</span
        >
      </div>
      <p v-else-if="voiceState === 'unavailable'" role="status">{{ t("studio.unavailable") }}</p>
      <p v-else class="sentence">{{ current?.text }}</p>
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
        >{{ profile.wpm }} {{ t("studio.unit")
        }}<input
          type="range"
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
