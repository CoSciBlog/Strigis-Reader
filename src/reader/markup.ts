import { parse, type DefaultTreeAdapterTypes as Tree } from "parse5";
import { archivePath, chapterStyles } from "./bookStyles";
import type { Block, BookStyle, TableCell, Visual } from "./types";

const skip = new Set([
  "head",
  "script",
  "noscript",
  "style",
  "math",
  "link",
  "iframe",
  "frame",
  "audio",
  "video",
  "object",
  "embed",
  "form",
  "template",
  "canvas",
]);
const breaks = new Set([
  "p",
  "div",
  "section",
  "li",
  "pre",
  "blockquote",
  "br",
  "hr",
  "tr",
  "figure",
  "figcaption",
]);
// Preserve the logical text while keeping presentation separate from anchors.
export function blocks(html: string, base: string, images: string[], files?: Map<string, string>) {
  if (html.length > 1500000 || html.split("<", 30001).length > 30000) throw Error("limit");
  const doc = parse(html);
  const styles = files ? chapterStyles(doc, base, files) : undefined;
  let paragraph: BookStyle = {},
    inline: BookStyle = {},
    semantic: BookStyle = {};
  let runs: NonNullable<Block["runs"]> = [];
  const list: Block[] = [];
  // Keep the original text blocks for saved positions, search and narration.
  // A presentation spans those blocks only in the word display.
  let visual: Exclude<Visual, { kind: "image" }> | undefined;
  let cell: TableCell | undefined;
  let caption = false;
  let buffer = "",
    heading = false,
    line = 0,
    occurrences = 0;
  const assets = new Set<number>();
  function flush() {
    const text = buffer.trimEnd();
    if (text) {
      const block: Block = { text, heading };
      if (Object.keys(paragraph).length) block.style = paragraph;
      if (runs.some((r) => Object.keys(r.style).length))
        block.runs = runs.filter((r) => r.start < text.length);
      list.push(block);
    }
    runs = [];
    buffer = "";
  }
  function finishLine() {
    flush();
    if (!visual && list.length > line + 1) {
      const parts = list.slice(line);
      if (parts.some((b) => b.image !== undefined) && parts.some((b) => b.image === undefined)) {
        for (const part of parts) {
          part.inlineGroup = line;
          if (heading) part.heading = true;
        }
      }
    }
    line = list.length;
  }
  function addImage(src: string, alt: string, width?: number | null) {
    flush();
    if (cell) cell.text += ` ${alt} `;
    const image = images.indexOf(archivePath(base, src) ?? "");
    // Repeated glyphs in a chapter can reference the same tiny bitmap hundreds of times.
    if (image >= 0 && occurrences++ < 512 && (assets.size < 24 || assets.has(image))) {
      assets.add(image);
      const block: Block = { text: alt, image };
      if (heading && width) block.headingWidth = width;
      list.push(block);
    } else if (alt) list.push({ text: alt });
  }
  function visit(n: Tree.Node, depth: number) {
    if (depth > 100 || list.length > 12000) throw Error("limit");
    if ("value" in n) {
      let part = n.value.replace(/\s+/gu, " ");
      if (!buffer || buffer.endsWith(" ")) part = part.trimStart();
      if (part && styles) runs.push({ start: buffer.length, style: inline, semantic });
      buffer += part;
      if (visual?.kind === "pre") visual.text += n.value;
      else if (cell) cell.text += n.value;
      else if (visual?.kind === "table" && caption) visual.caption += n.value;
      return;
    }
    if (n.nodeName === "svg" && "childNodes" in n) {
      // Some EPUB covers wrap one local raster in SVG. Extract only its archive
      // index, never render the SVG or follow links in nested or active content.
      const elements = n.childNodes.filter((child) => "tagName" in child);
      const child = elements[0];
      if (elements.length === 1 && child?.nodeName === "image" && "attrs" in child) {
        const href = child.attrs.find(
          (a) => a.name === "href" && (!a.prefix || a.prefix === "xlink"),
        );
        if (href) addImage(href.value, "");
      }
      return;
    }
    if (skip.has(n.nodeName)) return;
    const title = /^h[1-6]$/.test(n.nodeName);
    const begin = !visual && (n.nodeName === "table" || n.nodeName === "pre");
    const separate = begin || title || breaks.has(n.nodeName);
    if (separate) finishLine();
    const prior = { paragraph, inline, semantic };
    const styled = styles && "tagName" in n ? styles.push(n) : undefined;
    if (styled) {
      if (separate || n.nodeName === "body" || n.nodeName === "html") {
        const inherited: BookStyle = {};
        for (const key of [
          "textAlign",
          "textIndent",
          "fontStyle",
          "fontWeight",
          "fontVariant",
          "textTransform",
          "letterSpacing",
        ] as const) {
          if (paragraph[key]) inherited[key] = paragraph[key];
        }
        paragraph = { ...inherited, ...styled.style };
        inline = {};
        semantic = {};
      } else {
        inline = { ...inline, ...styled.style };
        if (styled.basic) semantic = { ...semantic, ...styled.basic };
      }
    }
    const start = list.length;
    if (begin)
      visual =
        n.nodeName === "table"
          ? { kind: "table", caption: "", rows: [] }
          : { kind: "pre", text: "" };
    const attr = (name: string) =>
      "attrs" in n ? (n.attrs.find((a) => a.name === name)?.value ?? "") : "";
    const span = (name: string) => Math.min(64, Math.max(1, Number.parseInt(attr(name), 10) || 1));
    const inTable = visual?.kind === "table";
    const beginCell = inTable && !cell && (n.nodeName === "th" || n.nodeName === "td");
    if (visual?.kind === "table") {
      if (n.nodeName === "caption") caption = true;
      if (n.nodeName === "tr" && !cell) visual.rows.push([]);
      if (beginCell) {
        cell = {
          text: "",
          header: n.nodeName === "th",
          columns: span("colspan"),
          rows: span("rowspan"),
        };
        visual.rows.at(-1)?.push(cell);
      }
      if (cell && separate) cell.text += " ";
    } else if (visual && n.nodeName === "br") visual.text += "\n";
    if (title) heading = true;
    if (n.nodeName === "img" && "attrs" in n) addImage(attr("src"), attr("alt"), styled?.width);
    if ("childNodes" in n) for (const child of n.childNodes) visit(child, depth + 1);
    if (separate) finishLine();
    if (beginCell && cell) {
      cell.text = cell.text.replace(/\s+/gu, " ").trim();
      cell = undefined;
    } else if (cell && separate) cell.text += " ";
    if (n.nodeName === "caption") caption = false;
    if (begin && visual) {
      let at = start;
      while (list[at]?.image !== undefined) at++;
      const first = list[at];
      if (
        first &&
        (visual.kind === "pre" ? visual.text.trim() : visual.rows.some((row) => row.length))
      )
        first.presentation = { visual, blocks: list.length - at };
      visual = undefined;
    }
    if (title) heading = false;
    if (styled) {
      styles?.pop();
      ({ paragraph, inline, semantic } = prior);
    }
  }
  visit(doc, 0);
  finishLine();
  return list;
}
