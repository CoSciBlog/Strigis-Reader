import { invoke, isTauri } from "@tauri-apps/api/core";
import { onUnmounted, ref, watch } from "vue";
import { usePreferences } from "./preferences";

interface ScreenOptions {
  full: boolean;
  menuInsets?: boolean;
  volume: boolean;
  awake: boolean;
  orientation: string;
}

// The shell and successive reader sessions share the same native window.
let pending = Promise.resolve();
export function applyScreen(token: string | null, options: ScreenOptions) {
  const request = pending.then(() =>
    invoke<{ battery?: number; touchExploration?: boolean }>("reader_device", { token, options }),
  );
  pending = request.then(
    () => {},
    () => {},
  );
  return request;
}

export function useAppScreen() {
  const prefs = usePreferences();
  const failed = ref(false);
  if (!isTauri()) return failed;
  watch(
    () => prefs.fullscreen,
    async (full, previous) => {
      if (!full && previous === undefined) return;
      try {
        await applyScreen(null, { full, volume: false, awake: false, orientation: "auto" });
        failed.value = false;
      } catch {
        failed.value = true;
        void invoke("reader_event", { speech: false }).catch(() => {});
      }
    },
    { immediate: true },
  );
  function exitFullscreen(event: KeyboardEvent) {
    if (
      event.key === "Escape" &&
      !event.defaultPrevented &&
      !document.querySelector("dialog[open]")
    )
      prefs.fullscreen = false;
  }
  window.addEventListener("keydown", exitFullscreen);
  onUnmounted(() => window.removeEventListener("keydown", exitFullscreen));
  return failed;
}
