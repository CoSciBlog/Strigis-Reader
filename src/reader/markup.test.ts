import { expect, test } from "vitest";
import { cues } from "./cues";
import { blocks } from "./markup";

test("untrusted markup can yield only inert text and local raster indices", () => {
  const html =
    '<head><style>body{display:none}</style></head><body><script>window.alert(1)</script><h1>One</h1><p onclick="bad()">Hello <b>reader</b>.</p><iframe src="https://invalid.test"></iframe><img src="https://invalid.test/image"/><img src="../img.png"><img src="../../img.png"><object>private</object></body>';
  const output = blocks(html, "OPS/book.xhtml", ["img.png"]);
  expect(output.map((b) => b.text)).toEqual(["One", "Hello reader.", ""]);
  expect(output.at(-1)?.image).toBe(0);
  expect(JSON.stringify(output)).not.toContain("invalid.test");
});
test("limit nested or excessive markup", () => {
  expect(() => blocks("<div>".repeat(180), "", [])).toThrow("limit");
  expect(() => blocks("<p>".repeat(30001), "", [])).toThrow("limit");
});
test("chapter ornaments and text glyphs keep logical offsets and paragraph boundaries", () => {
  const parsed = blocks(
    '<h1><span><img src="a.png" alt="2"></span>Title</h1>' +
      '<p>Left <em><img src="a.png"></em> Right</p><p><img src="a.png"></p>' +
      '<div>Caption<br><img src="a.png"></div>',
    "book.xhtml",
    ["a.png"],
  );
  expect(parsed.map((b) => b.inlineGroup)).toEqual([
    0,
    0,
    2,
    2,
    2,
    undefined,
    undefined,
    undefined,
  ]);
  expect(parsed.map((b) => b.text).join("\n")).toBe("2\nTitle\nLeft\n\nRight\n\nCaption\n");
  expect(parsed[0]).toMatchObject({ heading: true, image: 0 });
});
test("repeated symbols share the chapter asset budget", () => {
  const parsed = blocks('<p>Word<img src="x.jpg" alt="dot"></p>'.repeat(170), "book.xhtml", [
    "x.jpg",
  ]);
  expect(parsed.filter((b) => b.image === 0)).toHaveLength(170);
  expect(blocks('<img src="x.jpg">'.repeat(520), "book.xhtml", ["x.jpg"])).toHaveLength(512);
  const files = Array.from({ length: 26 }, (_, i) => `${i}.png`);
  expect(
    blocks(files.map((file) => `<img src="${file}">`).join(""), "book.xhtml", files),
  ).toHaveLength(24);
});
test("simple SVG cover wrappers resolve only a direct local raster", () => {
  const parse = (content: string) => blocks(`<svg>${content}</svg>`, "OPS/ch.xhtml", ["cover.jpg"]);
  for (const attr of ["xlink:href", "href"])
    expect(parse(`<image ${attr}="../cover.jpg"/>`)).toEqual([{ image: 0, text: "" }]);
  expect(parse('<image href="https://invalid.test/cover.jpg"/>')).toEqual([]);
  expect(parse('<g><image href="../cover.jpg"/></g>')).toEqual([]);
  expect(parse('<script>bad()</script><image href="../cover.jpg"/>')).toEqual([]);
});
test("word display keeps image and table stops in reading order without shifting text offsets", () => {
  const parsed = blocks(
    '<p>Start</p><img src="pic.png"><table><caption>Tides</caption>' +
      '<tr><th colspan="2">Day<script>unsafe</script></th></tr><tr><td>12<br>May</td><td>3 m</td></tr>' +
      "</table><pre>  a\n    b</pre><p>Finish</p>",
    "book.xhtml",
    ["pic.png"],
  );
  const slides = cues(parsed, "flash", 5, "en");
  expect(slides.map((s) => s.visual?.kind ?? s.text)).toEqual([
    "Start",
    "image",
    "table",
    "pre",
    "Finish",
  ]);
  expect(slides[1]).toMatchObject({ offset: 6, visual: { index: 0, alt: "" } });
  expect(slides[2]?.visual).toMatchObject({
    caption: "Tides",
    rows: [[{ header: true, columns: 2, text: "Day" }], [{ text: "12 May" }, { text: "3 m" }]],
  });
  expect(slides[3]?.visual).toMatchObject({ text: "  a\n    b" });
  const offset = parsed
    .map((b) => b.text)
    .join("\n")
    .indexOf("Finish");
  for (const mode of ["flash", "inText", "speech"] as const) {
    const items = cues(parsed, mode, 1, "en");
    expect(items.at(-1)?.offset).toBe(offset);
    if (mode !== "flash") expect(items.some((i) => i.visual)).toBe(false);
  }
});
test("image-only sections are playable and inline illustrations survive table grouping", () => {
  const parsed = blocks('<img src="a.png" alt="Cover">', "book.xhtml", ["a.png"]);
  expect(cues(parsed, "flash", 2, "en")).toMatchObject([
    { visual: { kind: "image", index: 0, alt: "Cover" } },
  ]);
  const table = blocks(
    '<table><tr><td>Map</td><td><img src="a.png" alt="River"></td></tr></table><p>Next</p>',
    "book.xhtml",
    ["a.png"],
  );
  expect(cues(table, "flash", 1, "en").map((s) => s.visual?.kind ?? s.text)).toEqual([
    "table",
    "image",
    "Next",
  ]);
});
