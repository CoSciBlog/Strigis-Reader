import { expect, test } from "vitest";
import { blocks } from "./markup";

test("local imports, grouped selectors, specificity and inline emphasis keep logical offsets", () => {
  const files = new Map([
    ["OPS/css/book.css", '@import "text.css"; .lead {text-align: left}'],
    [
      "OPS/css/text.css",
      '@import url("book.css"); .chapter > p.lead, h2 {text-align:center; text-indent:1.5em;margin:1em 0} p span.ital {font-style: italic}',
    ],
  ]);
  const html =
    '<head><link rel="stylesheet" href="../css/book.css"><style>@media screen {#part {font-weight:bold !important}}</style></head>' +
    '<body class="chapter"><p id="part" class="lead" style="font-weight:normal">Sea <span class="ital">wind</span><strong>!</strong></p><h2 style="text-align:right">End</h2></body>';
  const result = blocks(html, "OPS/text/ch.xhtml", [], files);
  expect(result).toHaveLength(2);
  expect(result[0]).toMatchObject({
    text: "Sea wind!",
    style: {
      textAlign: "center",
      fontWeight: "bold",
      textIndent: "1.5em",
      marginLeft: "0em",
      marginBottom: "1em",
    },
    runs: [
      { start: 0, style: {} },
      { start: 4, style: { fontStyle: "italic" }, semantic: {} },
      { start: 8, semantic: { fontWeight: "bold" } },
    ],
  });
  expect(result[1]?.style?.textAlign).toBe("right");
  expect(result.map(({ text }) => text)).toEqual(
    blocks(html, "OPS/text/ch.xhtml", []).map(({ text }) => text),
  );
});

test("only bounded, inert text formatting survives unsupported or remote CSS", () => {
  const html =
    '<link rel="stylesheet" href="https://example.org/a.css"><style>@import "../bad.css"; @media print {p{font-weight:bold}} p{background:url(x);position:fixed; display:none; color:transparent; font-size:900em; padding: 999px; line-height:0} </style>' +
    '<p style="font-style:url(bad);text-indent:var(--x);width:100%">Visible</p>';
  const [block] = blocks(
    html,
    "ch.xhtml",
    [],
    new Map([
      ["https://example.org/a.css", "p{font-weight:bold}"],
      ["bad.css", "p{font-style:italic}"],
    ]),
  );
  expect(block).toEqual({
    text: "Visible",
    heading: false,
    style: {
      fontSize: "2.5em",
      paddingTop: "3em",
      paddingLeft: "3em",
      paddingRight: "3em",
      paddingBottom: "3em",
      lineHeight: "1.1",
    },
  });
});
