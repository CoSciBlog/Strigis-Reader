import { onMounted, onUnmounted } from "vue";

const holdMs = 550;
const selector = "[data-tip], button, a[href], label, [data-widget][title], [role=img][title]";

function hint(target: EventTarget | null, keyboard = false) {
  if (!(target instanceof Element)) return;
  // Keep selection, book context actions and native editing gestures intact.
  if (
    target.closest(".reader-surface, .record, textarea, [contenteditable]") ||
    (!keyboard && target.matches("input:not([type=checkbox],[type=radio])"))
  )
    return;
  const owner = target.closest<HTMLElement>(selector);
  if (!owner || owner.matches(":disabled")) return;
  // Some slider labels contain an output before the actual input.
  const control =
    owner instanceof HTMLLabelElement
      ? (owner.querySelector<HTMLElement>("input, select") ?? owner.control)
      : owner;
  const text =
    owner.dataset.tip ||
    owner.ariaDescription ||
    owner.title ||
    owner.ariaLabel ||
    control?.ariaLabel;
  if (text) return { owner, control: control ?? owner, text };
}
type Hint = NonNullable<ReturnType<typeof hint>>;

function display({ owner, control, text }: Hint) {
  const tip = document.createElement("div");
  tip.id = "strigis-tooltip";
  tip.setAttribute("role", "tooltip");
  tip.textContent = text;
  if (typeof tip.showPopover === "function") tip.popover = "manual";
  // Keep the hint inside the active dialog or the app's main landmark.
  const host = owner.closest("dialog[open]") ?? document.querySelector("main") ?? document.body;
  host.append(tip);
  if (tip.popover) tip.showPopover();
  const bounds = owner.getBoundingClientRect();
  const { width, height } = tip.getBoundingClientRect();
  const edge = 10;
  const x = bounds.left + (bounds.width - width) / 2;
  const above = bounds.top - height - edge;
  const y = above >= edge ? above : bounds.bottom + edge;
  tip.style.left = `${Math.max(edge, Math.min(x, innerWidth - width - edge))}px`;
  tip.style.top = `${Math.max(edge, Math.min(y, innerHeight - height - edge))}px`;

  const previous = control.getAttribute("aria-describedby");
  if (text !== control.ariaLabel && text !== control.ariaDescription)
    control.setAttribute("aria-describedby", [previous, tip.id].filter(Boolean).join(" "));
  return () => {
    tip.remove();
    if (control.getAttribute("aria-describedby")?.split(" ").includes(tip.id)) {
      if (previous) control.setAttribute("aria-describedby", previous);
      else control.removeAttribute("aria-describedby");
    }
  };
}

// Delegate once so teleported dialogs and dynamically loaded tools work too.
export function useTooltips() {
  const controller = new AbortController();
  const options = { capture: true, signal: controller.signal };
  let timer: number | undefined;
  let remove: (() => void) | undefined;
  let press: PointerEvent | undefined;
  let consumed = false;
  let tabbing = false;
  function hide() {
    clearTimeout(timer);
    remove?.();
    remove = undefined;
    press = undefined;
  }
  function schedule(item: Hint) {
    timer = window.setTimeout(() => {
      if (!item.owner.isConnected || !item.owner.getClientRects().length) return;
      remove = display(item);
      consumed = !!press;
    }, holdMs);
  }
  function down(event: PointerEvent) {
    hide();
    consumed = tabbing = false;
    if (!event.isPrimary || event.button !== 0) return;
    const item = hint(event.target);
    if (!item) return;
    // Native desktop selects open on pointerdown, before a hold can be detected.
    if (event.pointerType === "mouse" && event.target instanceof HTMLSelectElement) return;
    press = event;
    schedule(item);
  }
  function move(event: PointerEvent) {
    if (press?.pointerId !== event.pointerId) return;
    if (Math.hypot(event.clientX - press.clientX, event.clientY - press.clientY) > 10) hide();
  }
  function up(event: PointerEvent) {
    if (press?.pointerId !== event.pointerId) return;
    press = undefined;
    clearTimeout(timer);
    if (remove) timer = window.setTimeout(hide, 2800);
  }
  onMounted(() => {
    document.addEventListener("pointerdown", down, options);
    document.addEventListener("pointermove", move, options);
    document.addEventListener("pointerup", up, options);
    document.addEventListener("pointercancel", hide, options);
    document.addEventListener(
      "contextmenu",
      (event) => {
        if (press && press.pointerType !== "mouse") event.preventDefault();
      },
      options,
    );
    document.addEventListener(
      "click",
      (event) => {
        // Touch browsers can synthesize a click after pointerup.
        if (!consumed || !event.detail) return;
        consumed = false;
        event.preventDefault();
        event.stopImmediatePropagation();
      },
      options,
    );
    document.addEventListener(
      "keydown",
      (event) => {
        tabbing = event.key === "Tab";
        if (event.key === "Escape" && remove) {
          event.preventDefault();
          event.stopImmediatePropagation();
        }
        hide();
      },
      options,
    );
    document.addEventListener(
      "focusin",
      (event) => {
        if (!tabbing) return;
        tabbing = false;
        const item = hint(event.target, true);
        if (item) schedule(item);
      },
      options,
    );
    document.addEventListener(
      "focusout",
      () => {
        if (!press && !consumed) hide();
      },
      options,
    );
    document.addEventListener("scroll", hide, options);
    document.addEventListener("close", hide, options);
    // Element blur also fires when a press moves focus to a different control.
    window.addEventListener("blur", hide, { signal: controller.signal });
    window.addEventListener("resize", hide, options);
    window.addEventListener("hashchange", hide, options);
  });
  onUnmounted(() => {
    controller.abort();
    hide();
  });
}
