import { expect, test, vi } from "vitest";
import { catalog } from "./catalog";
import { observeCover } from "./networkCover";

vi.mock("./catalog", () => ({ catalog: vi.fn() }));

test("share visible requests, skip hidden covers and ignore stale responses", async () => {
  const views = new Map<Element, (visible: boolean) => void>();
  vi.stubGlobal(
    "IntersectionObserver",
    class {
      constructor(private callback: (entries: { isIntersecting: boolean }[]) => void) {}
      observe(element: Element) {
        views.set(element, (isIntersecting) => this.callback([{ isIntersecting }]));
      }
      disconnect() {}
    },
  );
  const pending = new Map<string, (image: string) => void>();
  vi.mocked(catalog).mockImplementation((r) => {
    if (r.op !== "networkCover") throw Error(r.op);
    return new Promise<string>((resolve) => pending.set(r.file, resolve));
  });
  function card(file: string) {
    const element = {} as Element;
    const show = vi.fn();
    const stop = observeCover(element, "book", file, show);
    const visible = (value: boolean) => views.get(element)?.(value);
    return { visible, stop, show };
  }
  try {
    const shelf = card("one");
    const dialog = card("one");
    const other = card("two");
    const hidden = card("three");
    const next = card("four");
    expect(catalog).not.toHaveBeenCalled();
    for (const view of [shelf, dialog, other, hidden, next]) view.visible(true);
    expect(catalog).toHaveBeenCalledTimes(2);
    hidden.visible(false);
    shelf.stop();
    shelf.visible(true);
    pending.get("one")?.("cover");
    await Promise.resolve();
    expect(shelf.show).not.toHaveBeenCalled();
    expect(dialog.show).toHaveBeenCalledWith("cover");
    expect([...pending.keys()]).toEqual(["one", "two", "four"]);
    pending.get("two")?.("second");
    pending.get("four")?.("fourth");
    await Promise.resolve();
    expect(next.show).toHaveBeenCalledWith("fourth");
    expect(hidden.show).not.toHaveBeenCalled();
    expect(catalog).toHaveBeenCalledTimes(3);
  } finally {
    vi.unstubAllGlobals();
  }
});
