import { parse, type DefaultTreeAdapterTypes as Tree } from "parse5";
import type { Block } from "./types";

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
      return;
    }
    if (skip.has(n.nodeName)) return;
    const title = /^h[1-6]$/.test(n.nodeName);
    const separate = title || breaks.has(n.nodeName);
    if (separate) flush();
    if (title) heading = true;
    if (n.nodeName === "img" && "attrs" in n) {
      flush();
      const attr = (name: string) => n.attrs.find((a) => a.name === name)?.value ?? "";
      const image = localAsset(base, attr("src"), images);
      if (image >= 0 && assets++ < 24) list.push({ text: attr("alt"), image });
      else if (attr("alt")) list.push({ text: attr("alt") });
    }
    if ("childNodes" in n) for (const child of n.childNodes) visit(child, depth + 1);
    if (separate) flush();
    if (title) heading = false;
  }
  visit(doc, 0);
  flush();
  return list;
}
