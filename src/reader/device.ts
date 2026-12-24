import { invoke, isTauri } from "@tauri-apps/api/core";
import { ref } from "vue";
import type { Profile } from "./profiles";

export const android = typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);
export const touchExploration = ref(false);
export function warn(speech = false) {
  if (isTauri()) void invoke("reader_event", { speech }).catch(() => {});
}
export interface Voice {
  id: string;
  name: string;
  language: string;
}
export const voices = ref<Voice[]>([]);
export const voiceState = ref("idle");
export async function listVoices() {
  if (voiceState.value === "loading") return;
  voiceState.value = "loading";
  try {
    voices.value = isTauri() ? await invoke<Voice[]>("reader_voices") : [];
    voiceState.value = voices.value.length ? "ready" : "unavailable";
  } catch {
    voices.value = [];
    voiceState.value = "unavailable";
    warn(true);
  }
}
export function localVoice(id: string, locale: string) {
  return (
    voices.value.find((v) => v.id === id) ??
    voices.value.find((v) => v.language.startsWith(locale)) ??
    voices.value[0]
  );
}
export class Speaker {
  private audio?: AudioContext;
  private node?: AudioBufferSourceNode;
  private generation = 0;
  constructor(private token: string) {}
  async speak(text: string, voice: string, p: Profile) {
    const id = ++this.generation;
    if (!android) {
      this.audio ??= new AudioContext();
      await this.audio.resume();
    }
    if (this.generation !== id) return;
    const bytes = await invoke<ArrayBuffer>("reader_speak", {
      token: this.token,
      args: { voice, text, rate: p.rate, pitch: p.pitch },
    });
    if (id !== this.generation || !this.audio) return;
    const decoded = await this.audio.decodeAudioData(bytes);
    if (id !== this.generation) return;
    const node = this.audio.createBufferSource();
    this.node = node;
    node.buffer = decoded;
    node.connect(this.audio.destination);
    await new Promise<void>((resolve) => {
      node.onended = () => {
        node.disconnect();
        resolve();
      };
      node.start();
    });
  }
  stop() {
    this.generation++;
    this.node?.stop();
    this.node = undefined;
    if (android) void invoke("reader_silence").catch(() => warn(true));
  }
  close() {
    this.stop();
    void this.audio?.close();
  }
}

export class Device {
  private jobs = Promise.resolve();
  battery = ref<number>();
  constructor(
    private token: string,
    private failure: () => void,
  ) {}
  apply(p: Profile, full: boolean, volume: boolean, active = true) {
    this.jobs = this.jobs
      .then(async () => {
        const options = { full, volume, awake: p.awake, orientation: p.orientation };
        const data = await invoke<{ battery?: number; touchExploration?: boolean }>(
          "reader_device",
          {
            token: active ? this.token : null,
            options,
          },
        );
        this.battery.value = data.battery;
        touchExploration.value = data.touchExploration === true;
      })
      .catch(() => {
        warn();
        this.failure();
      });
    return this.jobs;
  }
}
