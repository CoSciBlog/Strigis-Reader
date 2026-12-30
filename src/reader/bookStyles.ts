import type { DefaultTreeAdapterTypes as Tree } from "parse5";
import type { BookStyle } from "./types";

// Only typed declarations cross the worker boundary. Never install a book's
// stylesheet, selectors, URLs, custom properties or generated content in the app.
type StyleKey = keyof BookStyle;
type Properties = BookStyle & { width?: number | null };
type Declarations = { normal: Properties; important: Properties };
const allowed = new Map<StyleKey, string[]>([
  ["textAlign", ["left", "right", "center", "justify", "start", "end"]],
  ["fontStyle", ["normal", "italic", "oblique"]],
  [
    "fontWeight",
    [
      "normal",
      "bold",
      "bolder",
      "lighter",
      "100",
      "200",
      "300",
      "400",
      "500",
      "600",
      "700",
      "800",
      "900",
    ],
  ],
  ["textDecoration", ["none", "underline", "line-through", "overline"]],
  ["textTransform", ["none", "uppercase", "lowercase", "capitalize"]],
  ["verticalAlign", ["sub", "super", "baseline", "middle"]],
  ["fontVariant", ["normal", "small-caps"]],
]);
function lengthInEm(raw: string, low: number, high: number) {
  const match = /^(-?(?:\d{1,5}(?:\.\d{1,5})?|\.\d{1,5}))(em|rem|pt|px|%)?$/.exec(raw);
  if (!match) return;
  const scale = match[2] === "pt" ? 12 : match[2] === "px" ? 16 : match[2] === "%" ? 100 : 1;
  return String(Math.min(high, Math.max(low, Number(match[1]) / scale)));
}
function assign(out: BookStyle, key: StyleKey, raw: string) {
  if (allowed.get(key)?.includes(raw)) out[key] = raw;
  else if (key === "fontSize" || key === "lineHeight") {
    const size = lengthInEm(raw, key === "fontSize" ? 0.65 : 1.1, 2.5);
    if (size) out[key] = key === "fontSize" ? size + "em" : size;
  } else if (
    key === "textIndent" ||
    key === "letterSpacing" ||
    /^(margin|padding)(Top|Right|Bottom|Left)$/.test(key)
  ) {
    const size = key === "letterSpacing" ? lengthInEm(raw, 0, 0.3) : lengthInEm(raw, 0, 3);
    if (size) out[key] = size + "em";
  }
}
function declarations(source: string) {
  const result: Declarations = { normal: {}, important: {} };
  for (const pair of source.slice(0, 8192).split(";")) {
    const at = pair.indexOf(":");
    if (at < 1 || pair.length > 180) continue;
    const key = pair
      .slice(0, at)
      .trim()
      .toLowerCase()
      .replace(/-([a-z])/g, (_, s: string) => s.toUpperCase()) as
      | keyof Properties
      | "margin"
      | "padding";
    const value = pair
      .slice(at + 1)
      .trim()
      .toLowerCase();
    const raw = value.replace(/\s*!\s*important$/, "");
    const out = raw === value ? result.normal : result.important;
    if (key === "width") {
      // Only a percentage hint for heading images, never a text layout property.
      if (raw === "auto") out.width = null;
      else if (/^\d{1,5}(?:\.\d{1,5})?%$/.test(raw))
        out.width = Math.min(30, Number.parseFloat(raw)) || null;
    } else if (key === "margin" || key === "padding") {
      const [top, right = top, bottom = top, left = right] = raw.split(/\s+/);
      if (top && right && bottom && left) {
        assign(out, (key + "Top") as StyleKey, top);
        assign(out, (key + "Right") as StyleKey, right);
        assign(out, (key + "Bottom") as StyleKey, bottom);
        assign(out, (key + "Left") as StyleKey, left);
      }
    } else assign(out, key, raw);
  }
  return result;
}

export function archivePath(base: string, href: string) {
  if (!href || href.startsWith("/") || href.includes(":") || href.includes("\\")) return;
  const parts = base.split("/").slice(0, -1);
  for (const piece of (href.split(/[?#]/)[0] ?? "").split("/")) {
    if (piece === ".." && !parts.pop()) return;
    if (piece && piece !== "." && piece !== "..") parts.push(piece.replaceAll("%20", " "));
  }
  return parts.join("/");
}
function attr(el: Tree.Element, name: string) {
  return el.attrs.find((a) => a.name === name)?.value ?? "";
}
const semantic = new Map<string, BookStyle>([
  ["i", { fontStyle: "italic" }],
  ["em", { fontStyle: "italic" }],
  ["strong", { fontWeight: "bold" }],
  ["b", { fontWeight: "bold" }],
  ["u", { textDecoration: "underline" }],
  ["s", { textDecoration: "line-through" }],
  ["sup", { verticalAlign: "super", fontSize: "0.75em" }],
  ["sub", { verticalAlign: "sub", fontSize: "0.75em" }],
  ["small", { fontSize: "0.85em" }],
]);
type Rule = { parts: string[][]; priority: number; values: Declarations };
const supportedMedia = (v: string) => !v || /^(all|screen)$/i.test(v.trim());

export function chapterStyles(doc: Tree.Document, base: string, files: Map<string, string>) {
  const rules = new Map<string, Rule[]>();
  let count = 0,
    budget = 1500000;
  const seen = new Set<string>();
  function load(path: string | undefined, depth: number) {
    if (!path || seen.has(path) || depth > 8) return;
    const css = files.get(path);
    if (!css) return;
    seen.add(path);
    read(css, path, depth);
  }
  function read(css: string, path: string, depth: number) {
    if (depth > 8 || budget < css.length) return;
    budget -= css.length;
    const source = css.replace(/\/\*[\s\S]*?(?:\*\/|$)/g, "");
    let start = 0,
      level = 0,
      header = "",
      quote = "";
    for (let i = 0; i < source.length && count < 6000; i++) {
      const c = source[i];
      if (c === "\\") {
        i++;
        continue;
      }
      if (quote) {
        if (c === quote) quote = "";
        continue;
      }
      if (c === "'" || c === '"') {
        quote = c;
        continue;
      }
      if (!level && c === ";") {
        const statement = source.slice(start, i).trim();
        start = i + 1;
        if (statement.length < 2048) {
          const href =
            /^@import\s+(?:url\(\s*)?["']?([^"'\s()]+)["']?\s*\)?(?:\s+(?:screen|all))?$/i.exec(
              statement,
            )?.[1];
          if (href) load(archivePath(path, href), depth + 1);
        }
      } else if (c === "{") {
        if (!level) {
          header = source.slice(start, i).trim();
          start = i + 1;
        }
        level++;
      } else if (c === "}" && level && --level === 0) {
        const body = source.slice(start, i);
        start = i + 1;
        if (/^@media\s+(all|screen)$/i.test(header)) {
          read(body, path, depth + 1);
          continue;
        }
        if (header.startsWith("@") || header.length > 2048) continue;
        const values = declarations(body);
        if (!Object.keys(values.normal).length && !Object.keys(values.important).length) continue;
        for (const raw of header.split(",")) {
          const selector = raw.trim().replace(/\s*>\s*/g, " > ");
          if (!selector || selector.length > 180 || count >= 6000) continue;
          const parts = selector.split(/\s+/).reverse();
          if (
            parts.length > 9 ||
            parts.some((p) => p !== ">" && !/^(?:\*|[a-zA-Z][\w-]*)?(?:[.#][\w-]+)*$/.test(p))
          )
            continue;
          const tokens = parts.map((p) => p.split(/(?=[.#])/));
          const key = tokens[0]?.at(-1);
          if (!key || key === ">" || parts.at(-1) === ">") continue;
          const priority =
            tokens
              .flat()
              .reduce(
                (s, t) =>
                  s +
                  (t.startsWith("#")
                    ? 10000
                    : t.startsWith(".")
                      ? 100
                      : t === "*" || t === ">"
                        ? 0
                        : 1),
                0,
              ) *
              10000 +
            count++;
          const bucket = rules.get(key) ?? [];
          bucket.push({ parts: tokens, priority, values });
          rules.set(key, bucket);
        }
      }
    }
  }
  function collect(node: Tree.Node, depth: number) {
    if (depth > 100 || !("childNodes" in node)) return;
    if (["svg", "script", "iframe", "object", "template"].includes(node.nodeName)) return;
    if ("tagName" in node && supportedMedia(attr(node, "media"))) {
      if (node.tagName === "link" && attr(node, "rel").toLowerCase() === "stylesheet")
        load(archivePath(base, attr(node, "href")), 0);
      if (node.tagName === "style")
        read(node.childNodes.map((n) => ("value" in n ? n.value : "")).join(""), base, 0);
    }
    for (const child of node.childNodes) collect(child, depth + 1);
  }
  collect(doc, 0);
  const stack: Set<string>[] = [];
  let checks = 500000;
  function matches({ parts }: Rule) {
    let pos = stack.length - 1,
      direct = true;
    for (const tokens of parts) {
      if (tokens[0] === ">") {
        direct = true;
        continue;
      }
      while (pos >= 0 && !tokens.every((t) => stack[pos]?.has(t))) {
        if (direct || --checks < 0) return false;
        pos--;
      }
      if (pos-- < 0) return false;
      direct = false;
    }
    return true;
  }
  return {
    pop() {
      stack.pop();
    },
    push(el: Tree.Element) {
      const tokens = new Set([
        "*",
        el.tagName,
        "#" + attr(el, "id"),
        ...attr(el, "class")
          .split(/\s+/)
          .slice(0, 64)
          .map((c) => "." + c),
      ]);
      stack.push(tokens);
      const active: Rule[] = [];
      for (const token of tokens) {
        if (checks <= 0) break;
        for (const rule of rules.get(token) ?? []) {
          if (--checks < 0) break;
          if (matches(rule)) active.push(rule);
        }
      }
      active.sort((a, b) => a.priority - b.priority);
      const basic = semantic.get(el.tagName);
      const resolved: Properties = { ...basic };
      const inline = declarations(attr(el, "style"));
      for (const group of ["normal", "important"] as const) {
        for (const rule of active) Object.assign(resolved, rule.values[group]);
        Object.assign(resolved, inline[group]);
      }
      const { width, ...style } = resolved;
      return { style, basic, width };
    },
  };
}
