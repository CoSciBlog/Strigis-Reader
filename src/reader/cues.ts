import type { Profile } from "./profiles";
import type { Block } from "./types";

export interface Cue {
  text: string;
  offset: number;
  end: boolean;
  count: number;
}
export function cues(blocks: Block[], rapid: boolean, group: number, locale: string) {
  const list: Cue[] = [];
  const sentences = new Intl.Segmenter(locale, { granularity: "sentence" });
  let base = 0;
  for (const block of blocks) {
    if (block.image === undefined) {
      const start = list.length;
      if (rapid) {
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
        for (const part of sentences.segment(block.text)) {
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
export function delay(item: Cue, p: Profile) {
  const unit = 60000 / p.wpm;
  return (
    unit *
    (item.count +
      (item.end && p.paragraphPause ? 2 : p.sentence && /[.!?…]["”’)]?$/u.test(item.text) ? 1 : 0))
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
