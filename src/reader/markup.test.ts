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
