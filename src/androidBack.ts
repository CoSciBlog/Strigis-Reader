import { onBackButtonPress } from "@tauri-apps/api/app";
import { isTauri } from "@tauri-apps/api/core";
import { watch } from "vue";
import { signal } from "./diagnostics/monitor";

function dismissOverlay() {
  const focused = document.activeElement;
  const menu = focused?.closest('[role="menu"]');
  if (menu) {
    menu.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    return true;
  }
  const dialog = focused?.closest("dialog[open]") ?? document.querySelector("dialog[open]");
  if (!(dialog instanceof HTMLDialogElement)) return false;
  if (dialog.requestClose) dialog.requestClose();
  else if (dialog.dispatchEvent(new Event("cancel", { cancelable: true }))) dialog.close();
  return true;
}

export function useAndroidBack(enabled: () => boolean, back: () => void) {
  if (!isTauri() || !/Android/i.test(navigator.userAgent)) return;
  watch(
    enabled,
    (active, _, cleanup) => {
      if (!active) return;
      let disposed = false;
      const registration = onBackButtonPress(() => {
        if (!disposed && enabled() && !dismissOverlay()) back();
      }).catch(() => signal("rejection"));
      // Registration can still be in flight when the user leaves the folder.
      cleanup(() => {
        disposed = true;
        void registration
          .then((listener) => listener?.unregister())
          .catch(() => signal("rejection"));
      });
    },
    { immediate: true },
  );
}
