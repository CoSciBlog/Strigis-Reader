import { type Adapter, flowing, type Source } from "./types";
export function plain(source: Source): Adapter {
  return {
    ...flowing,
    name: source.info.format === "FB2" ? "FictionBook XML" : "UTF-8",
    sections: source.info.sections,
    async text(index, signal) {
      const text = new TextDecoder().decode(await source.part(index, signal));
      return text
        .split(/\r?\n/)
        .filter((s) => s.trim())
        .map((line, i) => ({
          text: line,
          heading: !i && line === source.info.sections[index]?.title,
        }));
    },
    close() {},
  };
}
