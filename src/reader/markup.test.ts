import { expect, test } from "vitest";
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
