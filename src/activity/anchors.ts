import { flowBlocks } from "../reader/flowLayout";
import type { Anchor, Section } from "../reader/types";
import { colors, type Mark } from "./data";

export interface Passage {
  anchor: Anchor;
  quote: string;
}
function edge(node: Node, offset: number) {
  // Selecting a whole formatted paragraph can return element boundaries
  // between runs instead of offsets inside the text nodes.
  if (
    node instanceof HTMLElement &&
    !node.hasAttribute("data-start") &&
    node.matches("p,h2,span")
  ) {
    const child = node.childNodes[offset] ?? node.childNodes[offset - 1];
    if (child instanceof HTMLElement && child.hasAttribute("data-start"))
      return edge(child, offset === node.childNodes.length ? 1 : 0);
  }
  if (
    node instanceof HTMLElement &&
    node.hasAttribute("data-start") &&
    node.firstChild?.nodeType === Node.TEXT_NODE
  ) {
    return {
      sheet: node.closest<HTMLElement>(".leaf"),
      at: Number(node.dataset.start) + (offset ? node.textContent.length : 0),
    };
  }
  const block = node.parentElement;
  if (node.nodeType !== Node.TEXT_NODE || !block?.hasAttribute("data-start")) return;
  return { sheet: block.closest<HTMLElement>(".leaf"), at: Number(block.dataset.start) + offset };
}
function contents(sheet: Element, start: number, end: number) {
  const range = new Range();
  let first = false;
  for (const block of flowBlocks(sheet)) {
    const from = Number(block.getAttribute("data-start"));
    if (from > end) break;
    const node = block.firstChild;
    if (node?.nodeType !== Node.TEXT_NODE) continue;
    const limit = from + (node.textContent?.length ?? 0);
    if (start >= from && start <= limit) {
      range.setStart(node, start - from);
      first = true;
    }
    if (first && end >= from && end <= limit) {
      range.setEnd(node, end - from);
      return range;
    }
  }
}
function quoteOf(range: Range) {
  // Reflow blocks have one logical separator even when the OS copies two newlines.
  const first = range.startContainer.parentElement;
  const last = range.endContainer.parentElement;
  if (!first || !last) return "";
  if (first === last) return range.toString();
  const parts = [first.textContent?.slice(range.startOffset)];
  const sheet = first.closest(".leaf");
  if (!sheet) return "";
  const blocks = flowBlocks(sheet);
  let previous = first;
  for (let i = blocks.indexOf(first) + 1; i < blocks.length; i++) {
    const block = blocks[i];
    if (!block) break;
    if (Number(block.dataset.start) > Number(previous.dataset.start) + previous.textContent.length)
      parts.push("\n");
    if (block === last) break;
    if (block.querySelector("canvas")) return "";
    parts.push(block.textContent);
    previous = block;
  }
  parts.push(last.textContent?.slice(0, range.endOffset));
  return parts.join("");
}
export function selection(root: HTMLElement, sections: Section[]): Passage | undefined {
  const sel = window.getSelection();
  if (!sel || sel.isCollapsed || !sel.rangeCount) return;
  const r = sel.getRangeAt(0);
  const a = edge(r.startContainer, r.startOffset);
  const b = edge(r.endContainer, r.endOffset);
  if (!a?.sheet || a.sheet !== b?.sheet || !root.contains(a.sheet) || b.at - a.at > 4096) return;
  const section = sections[Number(a.sheet.dataset.index)];
  const normalized = contents(a.sheet, a.at, b.at);
  if (!normalized) return;
  // Double-click selection can include the space after a word, even in a different run.
  const raw = quoteOf(normalized);
  const quote = raw.trim();
  if (section && quote && raw.length === b.at - a.at) {
    const offset = a.at + raw.length - raw.trimStart().length;
    return { quote, anchor: { key: section.key, offset, ratio: 0 } };
  }
}
export function clearPaint() {
  for (const color of colors) {
    CSS.highlights?.delete(color);
    CSS.highlights?.delete(`bookmark-${color}`);
  }
}

export function startsInView(root: HTMLElement, range: Range) {
  const first = range.getClientRects()[0];
  if (!first) return false;
  const bounds = root.getBoundingClientRect();
  return (
    first.right > bounds.left &&
    first.left < bounds.right &&
    first.bottom > bounds.top &&
    first.top < bounds.bottom
  );
}

// Keep text nodes intact for selection, narration and reflow on older WebViews.
// Measuring each text run avoids rectangles covering entire interposed paragraphs.
function fallbackRects(sheet: HTMLElement, range: Range, mark: Mark, output: DocumentFragment) {
  const bounds = sheet.getBoundingClientRect();
  const blocks = flowBlocks(sheet);
  const first = range.startContainer.parentElement;
  if (!first) return;
  for (let i = blocks.indexOf(first); i < blocks.length; i++) {
    const node = blocks[i]?.firstChild;
    if (!node || node.nodeType !== Node.TEXT_NODE) break;
    const slice = new Range();
    slice.selectNodeContents(node);
    if (node === range.startContainer) slice.setStart(node, range.startOffset);
    if (node === range.endContainer) slice.setEnd(node, range.endOffset);
    for (const rect of slice.getClientRects()) {
      if (!rect.width || !rect.height) continue;
      const box = document.createElement("span");
      box.className = `mark-overlay ${mark.color}`;
      box.setAttribute("aria-hidden", "true");
      box.style.left = `${rect.left - bounds.left + sheet.scrollLeft}px`;
      box.style.top = `${rect.top - bounds.top + sheet.scrollTop}px`;
      box.style.width = `${rect.width}px`;
      box.style.height = `${rect.height}px`;
      output.append(box);
    }
    if (node === range.endContainer) break;
  }
}

export function paint(root: HTMLElement, sections: Section[], marks: Mark[], file: string) {
  clearPaint();
  for (const box of root.querySelectorAll(".mark-overlay")) box.remove();
  const failed = new Set<string>();
  const bookmarks: Range[] = [];
  const layers = new Map<string, Highlight>();
  for (const sheet of root.querySelectorAll<HTMLElement>(".leaf")) {
    const section = sections[Number(sheet.dataset.index)];
    const overlays = document.createDocumentFragment();
    const fallback = new Map<string, { range: Range; mark: Mark }>();
    for (const mark of marks) {
      if (!mark.quote || mark.file !== file || mark.anchor.key !== section?.key) continue;
      const start = mark.anchor.offset;
      const r = contents(sheet, start, start + mark.quote.length);
      if (!r || quoteOf(r) !== mark.quote) {
        failed.add(mark.id);
        continue;
      }
      const bookmark = mark.kind === "bookmark";
      if (bookmark) bookmarks.push(r);
      if (!CSS.highlights || typeof Highlight === "undefined") {
        const key = `${start}:${mark.quote.length}`;
        if (!bookmark || !fallback.has(key)) fallback.set(key, { range: r, mark });
        continue;
      }
      const name = bookmark ? `bookmark-${mark.color}` : mark.color;
      const layer = layers.get(name) ?? new Highlight();
      // An explicit highlight keeps its chosen color over a saved reading position.
      if (bookmark) layer.priority = -1;
      layer.add(r);
      layers.set(name, layer);
    }
    for (const { range, mark } of fallback.values()) fallbackRects(sheet, range, mark, overlays);
    if (overlays.childElementCount) sheet.append(overlays);
  }
  for (const [color, layer] of layers) CSS.highlights.set(color, layer);
  return { failed, bookmarks };
}
