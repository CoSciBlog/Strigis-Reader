import type { Profile } from "./profiles";
import type { Block, Visual } from "./types";

export interface Cue {
  text: string;
  offset: number;
  end: boolean;
  count: number;
  sentenceEnd?: boolean;
  visual?: Visual;
}
export function cues(
  blocks: Block[],
  mode: "speech" | Profile["rapidMode"],
  group: number,
  locale: string,
) {
  const list: Cue[] = [];
  const segmenter = new Intl.Segmenter(locale, {
    granularity: mode === "inText" ? "word" : "sentence",
  });
  let base = 0,
    covered = 0;
  for (const block of blocks) {
    if (mode === "flash" && block.presentation) covered = block.presentation.blocks;
    if (mode === "flash" && (block.image !== undefined || covered > 0)) {
      // Local illustrations inside a table still get their own full-size stop.
      const visual: Visual | undefined =
        block.image !== undefined
          ? { kind: "image", index: block.image, alt: block.text }
          : block.presentation?.visual;
      if (visual) {
        list.push({ visual, text: "", offset: base, end: true, count: 0 });
        if (list.length > 150000) throw Error("limit");
      }
      if (covered) covered--;
    } else if (block.image === undefined) {
      const start = list.length;
      if (mode === "inText") {
        for (const part of segmenter.segment(block.text)) {
          if (!part.isWordLike) {
            const previous = list.at(-1);
            if (previous && list.length > start && /[.!?…。！？]/u.test(part.segment))
              previous.sentenceEnd = true;
            continue;
          }
          list.push({ text: part.segment, offset: base + part.index, end: false, count: 1 });
          if (list.length > 150000) throw Error("limit");
        }
      } else if (mode === "flash") {
        let count = 0;
        for (const hit of block.text.matchAll(/\S+/gu)) {
          const prev = list.at(-1);
          if (prev && count > 0 && count < group && !/[.!?…]["”’)]?$/u.test(prev.text)) {
            prev.text += ` ${hit[0]}`;
            prev.count++;
            count++;
          } else {
            list.push({ text: hit[0], offset: base + hit.index, end: false, count: 1 });
            count = 1;
          }
          if (list.length > 150000) throw Error("limit");
        }
      } else {
        for (const part of segmenter.segment(block.text)) {
          let at = 0;
          while (at < part.segment.length) {
            let end = Math.min(at + 480, part.segment.length);
            if (end < part.segment.length) {
              const split = part.segment.lastIndexOf(" ", end);
              if (split > at + 200) end = split;
              if (/[\uD800-\uDBFF]/.test(part.segment[end - 1] ?? "")) end--;
            }
            const raw = part.segment.slice(at, end);
            const text = raw.trim();
            if (text)
              list.push({
                text,
                offset: base + part.index + at + raw.indexOf(text),
                end: false,
                count: text.split(/\s+/).length,
              });
            if (list.length > 50000) throw Error("limit");
            at = end;
          }
        }
      }
      const last = list.at(-1);
      if (last && list.length > start) last.end = true;
    }
    base += block.text.length + 1;
  }
  return list;
}
export function cueIndex(items: Cue[], offset: number) {
  const i = items.findIndex((v) => v.offset > offset);
  return i < 0 ? Math.max(0, items.length - 1) : Math.max(0, i - 1);
}
export function delay(item: Cue, p: Profile, pageTurn = false) {
  const unit = 60000 / p.wpm;
  const pagePause = pageTurn && p.pagePause && p.rapidMode === "inText" && p.flow === "paged";
  return (
    unit *
    (item.count +
      (pagePause ? 2 : 0) +
      (item.end && p.paragraphPause
        ? 2
        : p.sentence && (item.sentenceEnd || /[.!?…]["”’)]?$/u.test(item.text))
          ? 1
          : 0))
  );
}
export function recognition(text: string, locale: string) {
  const chars = Array.from(
    new Intl.Segmenter(locale, { granularity: "grapheme" }).segment(text),
    (s) => s.segment,
  );
  const first = chars.findIndex((c) => /\s/.test(c));
  const index = Math.min(4, Math.floor((first === -1 ? chars.length : first) * 0.35));
  return [chars.slice(0, index).join(""), chars[index], chars.slice(index + 1).join("")];
}
