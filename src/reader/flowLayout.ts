import type { Block } from "./types";

// Logical blocks retain their own offsets even when several share a paragraph.
// Leaves are immutable after construction. Cache the index for word following.
const indices = new WeakMap<Element, HTMLElement[]>();
export function flowBlocks(sheet: Element) {
  let elements = indices.get(sheet);
  if (!elements) {
    elements = Array.from(sheet.querySelectorAll<HTMLElement>("[data-start]"));
    indices.set(sheet, elements);
  }
  return elements;
}

export function appendBlocks(
  sheet: HTMLElement,
  blocks: Block[],
  sizes: ReadonlyMap<number, [number, number] | null>,
  ignoreBookCss = false,
) {
  let offset = 0;
  let group: number | undefined;
  let line: HTMLElement | undefined;
  for (const block of blocks) {
    const size = block.image === undefined ? undefined : sizes.get(block.image);
    const longest = size ? Math.max(...size) : 0;
    const inline = block.inlineGroup !== undefined && (block.heading || longest <= 384);
    const tag = block.heading ? "h2" : "p";
    if (inline && (!line || group !== block.inlineGroup)) {
      line = document.createElement(tag);
      sheet.append(line);
    }
    if (!inline) line = undefined;
    group = block.inlineGroup;
    const el = document.createElement(line ? "span" : tag);
    const start = offset;
    el.dataset.start = String(start);
    offset += block.text.length + 1;
    if (block.image === undefined) {
      if (!ignoreBookCss && block.style) Object.assign((line ?? el).style, block.style);
      if (
        block.runs?.length &&
        (!ignoreBookCss || block.runs.some((r) => Object.keys(r.semantic).length))
      ) {
        // Inline leaves share one logical block. No extra offset or separator
        // is inserted at an emphasis or CSS boundary.
        delete el.dataset.start;
        for (const [i, run] of block.runs.entries()) {
          const span = document.createElement("span");
          span.dataset.start = String(start + run.start);
          span.textContent = block.text.slice(run.start, block.runs[i + 1]?.start);
          Object.assign(span.style, ignoreBookCss ? run.semantic : run.style);
          el.append(span);
        }
      } else el.textContent = block.text;
    } else {
      el.className = line ? "inline-icon" : size && longest <= 256 ? "ornament" : "illustration";
      const canvas = document.createElement("canvas");
      canvas.dataset.image = String(block.image);
      canvas.setAttribute("aria-label", block.text);
      if (size) {
        canvas.style.setProperty("--aspect", String(size[0] / size[1]));
        canvas.style.setProperty("--natural-width", `${size[0]}px`);
        if (line && block.headingWidth && !ignoreBookCss) {
          canvas.className = "heading-ornament";
          canvas.style.setProperty("--heading-width", `${block.headingWidth}%`);
        }
      }
      el.append(canvas);
    }
    (line ?? sheet).append(el);
  }
}
