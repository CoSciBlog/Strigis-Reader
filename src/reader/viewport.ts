import type { Engine } from "./engine";
import { appendBlocks, flowBlocks } from "./flowLayout";
import { type Anchor, check, imageLimits, paintImage, type Settings } from "./types";

const clamp = (v: number) => Math.max(0, Math.min(1, v));
function locate(text: Node, offset: number) {
  const range = document.createRange();
  range.setStart(text, Math.max(0, Math.min(offset, (text.textContent?.length ?? 1) - 1)));
  range.setEnd(text, Math.min(offset + 1, text.textContent?.length ?? 0));
  return range.getBoundingClientRect();
}

export class Viewport {
  constructor(
    readonly engine: Engine,
    readonly root: HTMLElement,
    readonly settings: Settings,
  ) {}
  index = 0;
  column = 0;
  columns = 1;
  get spread() {
    return this.settings.layout === "spread" ? 2 : 1;
  }
  get vertical() {
    return this.settings.layout === "scroll";
  }
  get count() {
    return this.engine.active.sections.length;
  }
  get step() {
    return this.settings.rtl ? -1 : 1;
  }
  get sheet() {
    return this.root.querySelector<HTMLElement>("[data-current]");
  }
  private enableViewer(canvas: HTMLCanvasElement) {
    if (!this.settings.enlargeImages || canvas.dataset.image === undefined) return;
    canvas.setAttribute("role", "button");
    canvas.setAttribute("aria-haspopup", "dialog");
    canvas.setAttribute(
      "aria-label",
      canvas.getAttribute("aria-label") || this.settings.imageLabel,
    );
    canvas.tabIndex = 0;
  }
  private async chapter(index: number, signal: AbortSignal) {
    const sheet = document.createElement("article");
    sheet.className = "leaf";
    sheet.dir = this.settings.rtl ? "rtl" : "ltr";
    if (this.engine.active.page) {
      const canvas = await this.engine.active.page(index, signal);
      check(signal);
      const { zoom, fit } = this.settings;
      const scaleX = this.root.clientWidth / this.spread / canvas.width;
      const scaleY = this.root.clientHeight / canvas.height;
      const scale =
        (fit === "width" ? scaleX : fit === "height" ? scaleY : Math.min(scaleX, scaleY)) * zoom;
      canvas.style.width = `${Math.max(1, Math.floor(canvas.width * scale))}px`;
      canvas.style.height = `${Math.max(1, Math.floor(canvas.height * scale))}px`;
      canvas.dataset.page = String(index + 1);
      this.enableViewer(canvas);
      sheet.append(canvas);
    } else {
      const data = await this.engine.blocks(index, signal);
      const sizes = await this.engine.source.imageSizes(data, signal);
      check(signal);
      appendBlocks(sheet, data, sizes, this.settings.ignoreBookCss);
      if (!sheet.childElementCount) throw Error("invalid");
    }
    sheet.dataset.index = String(index);
    return sheet;
  }
  private observer?: IntersectionObserver;
  dispose() {
    this.observer?.disconnect();
  }
  private observeImages(signal: AbortSignal) {
    let pending = Promise.resolve();
    const visible = new Set<HTMLCanvasElement>();
    const icons = new Map<number, HTMLCanvasElement>();
    this.observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const canvas = entry.target as HTMLCanvasElement;
          if (!entry.isIntersecting) {
            visible.delete(canvas);
            canvas.removeAttribute("tabindex");
            canvas.width = 0;
            canvas.height = 0;
            continue;
          }
          visible.add(canvas);
          pending = pending
            .then(async () => {
              if (!canvas.isConnected || signal.aborted || !visible.has(canvas)) return;
              const image = Number(canvas.dataset.image);
              const icon = canvas.parentElement?.classList.contains("inline-icon");
              const cached = icon && icons.get(image);
              if (cached && cached !== canvas && cached.width) {
                paintImage(canvas, cached, imageLimits.icon);
              } else {
                const limit = this.settings.fitImages ? imageLimits.fitted : imageLimits.inline;
                await this.engine.source.drawImage(
                  canvas,
                  image,
                  signal,
                  icon ? imageLimits.icon : limit,
                );
                if (icon) icons.set(image, canvas);
              }
              if (!visible.has(canvas)) {
                canvas.width = canvas.height = 0;
                return;
              }
              if (!canvas.style.getPropertyValue("--aspect") && canvas.closest(".illustration"))
                canvas.style.setProperty("--aspect", String(canvas.width / canvas.height));
              this.enableViewer(canvas);
            })
            .catch(() => {
              if (!signal.aborted) {
                this.engine.failures++;
                canvas.replaceWith(canvas.getAttribute("aria-label") || "");
              }
            });
        }
      },
      { root: this.root },
    );
    for (const img of this.root.querySelectorAll("canvas[data-image]")) this.observer.observe(img);
  }
  async show(index: number, anchor?: Anchor, end = false) {
    if (index < 0 || index >= this.count) return;
    return this.engine.render(async (signal) => {
      const current = await this.chapter(index, signal);
      current.dataset.current = "1";
      const sheets = [current];
      if ((this.vertical || this.spread === 2) && index + 1 < this.count)
        sheets.push(await this.chapter(index + 1, signal));
      if (this.vertical && index > 0) sheets.unshift(await this.chapter(index - 1, signal));
      check(signal);
      this.dispose();
      this.index = index;
      this.root.className = `reader-stage ${this.settings.layout}${this.engine.active.page ? " fixed" : " flow"}`;
      this.root.classList.toggle("fit-images", this.settings.fitImages);
      this.root.dir = this.settings.rtl ? "rtl" : "ltr";
      this.root.style.setProperty("--reading-size", `${this.settings.size}%`);
      this.root.replaceChildren(...sheets);
      this.columns =
        this.settings.layout === "paged"
          ? Math.max(1, Math.round(current.scrollWidth / current.clientWidth))
          : 1;
      this.column = 0;
      this.root.scrollTop = this.vertical ? current.offsetTop : 0;
      this.root.scrollLeft = 0;
      if (this.engine.active.page) {
        this.root.classList.toggle("pan-x", this.root.scrollWidth > this.root.clientWidth + 1);
        this.root.scrollTop +=
          (end ? 1 : (anchor?.ratio ?? 0)) *
          Math.max(0, current.offsetHeight - this.root.clientHeight);
      } else {
        this.observeImages(signal);
        if (end) {
          this.moveColumn(this.columns - 1);
          if (this.vertical)
            this.root.scrollTop += Math.max(0, current.offsetHeight - this.root.clientHeight);
        } else if (anchor) this.restore(current, anchor.offset);
      }
      return true;
    });
  }
  clearGuide() {
    CSS.highlights?.delete("spoken");
    for (const rect of this.root.querySelectorAll(".word-guide")) rect.remove();
  }
  follow(offset: number, length: number) {
    const sheet = this.sheet;
    if (!sheet) return;
    const target = this.restore(sheet, offset, true);
    if (!length) {
      this.clearGuide();
      return;
    }
    if (!target || target.firstChild?.nodeType !== Node.TEXT_NODE) return;
    const text = target.firstChild;
    const start = Math.min(
      text.textContent?.length ?? 0,
      Math.max(0, offset - Number(target.dataset.start)),
    );
    const range = document.createRange();
    range.setStart(text, start);
    // A word can span several adjacent styles within the same paragraph.
    let tail = target;
    let end = start + length;
    while (end > tail.textContent.length) {
      const next = tail.nextElementSibling;
      if (
        !(next instanceof HTMLElement) ||
        next.firstChild?.nodeType !== Node.TEXT_NODE ||
        Number(next.dataset.start) !== Number(tail.dataset.start) + tail.textContent.length
      )
        break;
      end -= tail.textContent.length;
      tail = next;
    }
    range.setEnd(tail.firstChild ?? text, Math.min(end, tail.textContent.length));
    if (CSS.highlights) {
      const guide = new Highlight(range);
      guide.priority = 1;
      CSS.highlights.set("spoken", guide);
      return;
    }
    // Older WebViews can paint the range without splitting the chapter's text nodes.
    this.clearGuide();
    const bounds = this.root.getBoundingClientRect();
    for (const rect of range.getClientRects()) {
      const overlay = document.createElement("span");
      overlay.className = "word-guide";
      overlay.style.left = `${rect.left - bounds.left + this.root.scrollLeft}px`;
      overlay.style.top = `${rect.top - bounds.top + this.root.scrollTop}px`;
      overlay.style.width = `${rect.width}px`;
      overlay.style.height = `${rect.height}px`;
      this.root.append(overlay);
    }
  }
  private restore(sheet: HTMLElement, offset: number, following = false) {
    // Locate the active block without scanning the chapter on every RSVP tick.
    const blocks = flowBlocks(sheet);
    let lo = 0,
      hi = blocks.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (Number(blocks[mid]?.dataset.start) <= offset) lo = mid + 1;
      else hi = mid;
    }
    const target = blocks[Math.max(0, lo - 1)];
    if (!target) return;
    const rect =
      target.firstChild?.nodeType === Node.TEXT_NODE
        ? locate(target.firstChild, offset - Number(target.dataset.start))
        : target.getBoundingClientRect();
    const bounds = this.root.getBoundingClientRect();
    if (this.vertical) {
      if (!following) this.root.scrollTop += rect.top - bounds.top - 8;
      else if (rect.top < bounds.top || rect.bottom > bounds.bottom)
        this.root.scrollTop += rect.top - bounds.top - bounds.height * 0.3;
    } else {
      const distance = this.step === 1 ? rect.left - bounds.left : bounds.right - rect.right;
      this.moveColumn(this.column + Math.floor(distance / this.root.clientWidth));
    }
    return target;
  }
  moveColumn(n: number) {
    this.column = Math.max(0, Math.min(n, this.columns - 1));
    const el = this.sheet;
    if (el) el.scrollLeft = this.step * this.column * el.clientWidth;
  }
  adjacent() {
    if (!this.vertical) return this.index;
    const { scrollTop, clientHeight } = this.root;
    const sheet = this.sheet;
    if (!sheet) return this.index;
    if (scrollTop < sheet.offsetTop - 1 && this.index > 0) return this.index - 1;
    if (
      this.index + 1 < this.count &&
      (scrollTop >= sheet.offsetTop + sheet.offsetHeight - 1 ||
        scrollTop + clientHeight >= this.root.scrollHeight - 1)
    )
      return this.index + 1;
    return this.index;
  }
  position(index = this.index) {
    const sheet = this.root.querySelector<HTMLElement>(`[data-index="${index}"]`);
    const key = this.engine.active.sections[index]?.key ?? "";
    if (!sheet) return { key, offset: 0, ratio: 0 };
    const bounds = this.root.getBoundingClientRect();
    const ratio = this.vertical
      ? clamp(
          (this.root.scrollTop - sheet.offsetTop) /
            Math.max(1, sheet.offsetHeight - this.root.clientHeight),
        )
      : this.engine.active.page
        ? clamp(this.root.scrollTop / Math.max(1, this.root.scrollHeight - this.root.clientHeight))
        : this.column / Math.max(1, this.columns - 1);
    let offset = 0;
    if (!this.engine.active.page) {
      for (const el of flowBlocks(sheet)) {
        const rect = el.getBoundingClientRect();
        if (rect.bottom <= bounds.top || rect.right <= bounds.left || rect.left >= bounds.right)
          continue;
        offset = Number(el.dataset.start);
        const text = el.firstChild;
        if (text?.nodeType === Node.TEXT_NODE) {
          let lo = 0,
            hi = text.textContent?.length ?? 0;
          while (lo < hi) {
            const mid = (lo + hi) >> 1;
            const r = locate(text, mid);
            const before = this.vertical
              ? r.bottom <= bounds.top
              : this.step === 1
                ? r.right <= bounds.left
                : r.left >= bounds.right;
            if (before) lo = mid + 1;
            else hi = mid;
          }
          offset += lo;
        }
        break;
      }
    }
    return { key, offset, ratio };
  }
  progress(anchor: Anchor) {
    const local = this.engine.active.page
      ? this.spread
      : this.columns > 1
        ? (this.column + 1) / this.columns
        : this.vertical
          ? anchor.ratio
          : 1;
    return clamp((this.index + local) / this.count);
  }
}
