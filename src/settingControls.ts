import type { ObjectDirective } from "vue";

// Keep native labels for accessible names and hold-to-help, without forwarding taps.
function guardSettingLabels(event: MouseEvent) {
  const target = event.target;
  if (!(target instanceof Element)) return;
  const control = target.closest("label")?.control;
  if (
    control instanceof HTMLInputElement &&
    target !== control &&
    (control.type === "checkbox" || control.type === "range")
  ) {
    event.preventDefault();
  }
}

export const vSettingControls: ObjectDirective<HTMLElement> = {
  mounted(el) {
    el.addEventListener("click", guardSettingLabels, true);
  },
  unmounted(el) {
    el.removeEventListener("click", guardSettingLabels, true);
  },
};
