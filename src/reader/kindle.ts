import { initKf8File, initMobiFile } from "@lingo-reader/mobi-parser";
import { blocks } from "./markup";

// Validate Palm record boundaries before handing content to the browser parser.
// A dual book's EXTH 121 points to the second header. Check both for encryption.
function inspect(data: Uint8Array) {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const u32 = (i: number) => view.getUint32(i);
  const u16 = (i: number) => view.getUint16(i);
  const count = u16(76);
  if (count < 2 || count > 12000) throw Error("limit");
  const offsets = Array.from({ length: count }, (_, i) => u32(78 + 8 * i));
  offsets.push(data.length);
  let last = 77 + 8 * count;
  for (const next of offsets) {
    if (next <= last || next > data.length) throw Error("invalid");
    last = next;
  }
  function header(n: number, dual: boolean): boolean {
    const p = offsets[n],
      end = offsets[n + 1];
    if (p === undefined || !end || p + 132 > end || u32(p + 16) !== 0x4d4f4249)
      throw Error("invalid");
    if (u16(p + 12)) throw Error("protected");
    const kf = u32(p + 36) >= 8;
    if (dual && !kf) throw Error("invalid");
    const records = u16(p + 8);
    if (![1, 2].includes(u16(p)) || !records || records + n >= count) throw Error("unsupported");
    if (u32(p + 4) > (kf ? 12 : 3) * 1048576 || records > (kf ? 3100 : 800)) throw Error("limit");
    for (let j = n + 1; j <= n + records; j++) {
      if ((offsets[j + 1] ?? 0) - (offsets[j] ?? 0) > 8192) throw Error("limit");
    }
    if (kf) return true;
    let pos = p + 16 + u32(p + 20);
    if (!(u32(p + 128) & 64) || pos + 12 > end || u32(pos) !== 0x45585448)
      throw Error("unsupported");
    const fields = u32(pos + 8);
    if (fields > 1024) throw Error("limit");
    pos += 12;
    for (let i = 0; i < fields; i++) {
      const kind = u32(pos),
        length = u32(pos + 4);
      if (length < 8 || pos + length > end) throw Error("invalid");
      if (kind === 121 && length === 12 && u32(pos + 8) !== 0xffffffff)
        return header(u32(pos + 8), true);
      pos += length;
    }
    return false;
  }
  return header(0, false);
}
export async function kindle(data: Uint8Array) {
  const kf = inspect(data);
  const book = await (kf ? initKf8File : initMobiFile)(data);
  const spine = book.getSpine();
  if (!spine.length || spine.length > 2000) throw Error("invalid");
  const toc = book.getToc();
  const sections = spine.map((_item, i) => ({
    key: String(i),
    title: toc[i]?.label?.slice(0, 180) ?? "",
  }));
  return {
    sections,
    name: kf ? "Lingo KF8" : "Lingo MOBI 6",
    read(index: number) {
      const item = spine[index];
      const html = item && book.loadChapter(item.id)?.html;
      if (!html) throw Error("invalid");
      return blocks(html, "", []);
    },
  };
}
