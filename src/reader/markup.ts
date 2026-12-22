import { parse, type DefaultTreeAdapterTypes as Tree } from "parse5";
import type { Block, TableCell, Visual } from "./types";

const skip = new Set([
  "head",
  "script",
  "noscript",
  "style",
  "svg",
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
function localAsset(base: string, href: string, images: string[]) {
  if (!href || href.startsWith("/") || href.includes(":") || href.includes("\\")) return -1;
  const parts = base.split("/").slice(0, -1);
  const path = href.split(/[?#]/)[0] ?? "";
  for (const piece of path.split("/")) {
    if (piece === ".." && !parts.pop()) return -1;
    if (piece && piece !== "." && piece !== "..") parts.push(piece.replaceAll("%20", " "));
  }
  return images.indexOf(parts.join("/"));
}
// Parse into inert data. No document parser, URLs, CSS or publisher markup enter the WebView.
export function blocks(html: string, base: string, images: string[]) {
  if (html.length > 1500000 || html.split("<", 30001).length > 30000) throw Error("limit");
  const doc = parse(html);
  const list: Block[] = [];
  // Keep the original text blocks for saved positions, search and narration.
  // A presentation spans those blocks only in the word display.
  let visual: Exclude<Visual, { kind: "image" }> | undefined;
  let cell: TableCell | undefined;
  let caption = false;
  let buffer = "",
    heading = false,
    assets = 0;
  function flush() {
    const text = buffer.replace(/\s+/gu, " ").trim();
    if (text) list.push({ text, heading });
    buffer = "";
  }
  function visit(n: Tree.Node, depth: number) {
    if (depth > 100 || list.length > 12000) throw Error("limit");
    if ("value" in n) {
      buffer += n.value;
      if (visual?.kind === "pre") visual.text += n.value;
      else if (cell) cell.text += n.value;
      else if (visual?.kind === "table" && caption) visual.caption += n.value;
      return;
    }
    if (skip.has(n.nodeName)) return;
    const title = /^h[1-6]$/.test(n.nodeName);
    const begin = !visual && (n.nodeName === "table" || n.nodeName === "pre");
    const separate = begin || title || breaks.has(n.nodeName);
    if (separate) flush();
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
    if (n.nodeName === "img" && "attrs" in n) {
      flush();
      if (cell) cell.text += ` ${attr("alt")} `;
      const image = localAsset(base, attr("src"), images);
      if (image >= 0 && assets++ < 24) list.push({ text: attr("alt"), image });
      else if (attr("alt")) list.push({ text: attr("alt") });
    }
    if ("childNodes" in n) for (const child of n.childNodes) visit(child, depth + 1);
    if (separate) flush();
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
  }
  visit(doc, 0);
  flush();
  return list;
}
