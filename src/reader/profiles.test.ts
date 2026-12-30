import { expect, test } from "vitest";
import { cueIndex, cues, delay, recognition } from "./cues";
import { fontLimit, validateFont } from "./font";
import { Meter } from "./meter";
import {
  actionFor,
  base,
  defaultControls,
  documentV1,
  keyboard,
  rapidFields,
  resolveProfile,
  themes,
  volumePreset,
  volumePresets,
} from "./profiles";

test("fullscreen follows the app unless a validated reading preference overrides it", () => {
  expect(resolveProfile(documentV1()).screenMode).toBe("appScreen");
  const doc = documentV1({
    layers: {
      global: { screenMode: "fullscreen" },
      EPUB: { screenMode: "windowed" },
      "book-a": { screenMode: "appScreen" },
      "book-b": { screenMode: true },
    },
  });
  expect(resolveProfile(doc, "PDF").screenMode).toBe("fullscreen");
  expect(resolveProfile(doc, "EPUB", "book-a").screenMode).toBe("appScreen");
  expect(resolveProfile(doc, "EPUB", "book-b").screenMode).toBe("windowed");
});

test("system bar visibility follows validated display overrides", () => {
  const doc = documentV1({
    layers: {
      global: { systemBarsWithMenus: "true" },
      EPUB: { systemBarsWithMenus: true },
      "book-a": { systemBarsWithMenus: false },
    },
  });
  expect(resolveProfile(doc).systemBarsWithMenus).toBe(false);
  expect(resolveProfile(doc, "EPUB").systemBarsWithMenus).toBe(true);
  expect(resolveProfile(doc, "EPUB", "book-a").systemBarsWithMenus).toBe(false);
});

test("reader menu restores custom order and keeps every command reachable exactly once", () => {
  const defaults = documentV1({}).menu;
  expect(defaults.top).toContain("rapid");
  const menu = documentV1({
    menu: { top: ["listen", "metrics", "bogus", "listen"], side: ["rapid", "layout", "metrics"] },
  }).menu;
  expect(menu.top).toEqual(["listen", "metrics", "contents", "find"]);
  expect(menu.side).toEqual(["rapid", "layout", "marks", "focus", "full"]);
  expect(documentV1({ menu }).menu).toEqual(menu);
  expect(documentV1({ menu: { top: false, side: [null, "__proto__"] } }).menu).toEqual(defaults);
});

test("the progress bar inherits legacy visibility once and validates saved choices", () => {
  expect(documentV1({}).progressBar.position).toBe("footer");
  const widgets = { progress: { zones: [] } };
  expect(documentV1({ widgets }).progressBar.position).toBe("off");
  expect(
    documentV1({ progressBar: { position: "center", scope: 1, markers: "false" } }).progressBar,
  ).toEqual({ position: "footer", scope: "book", markers: true });
  for (const position of ["off", "footer", "left", "right", "top", "bottom"]) {
    const progressBar = { position, scope: "chapter", markers: false };
    const doc = documentV1({ widgets, progressBar });
    expect(documentV1(JSON.parse(JSON.stringify(doc))).progressBar).toEqual(progressBar);
  }
});

test("volume presets survive reload without replacing custom key assignments", () => {
  expect(volumePreset(defaultControls)).toBe("pages");
  for (const { id, volumeUp, volumeDown } of volumePresets) {
    const { controls } = documentV1({ controls: { volume: true, volumeUp, volumeDown } });
    expect(controls.volume).toBe(true);
    expect(volumePreset(controls)).toBe(id);
  }
  const { controls } = documentV1({ controls: { volumeUp: "next", volumeDown: "prev" } });
  expect(volumePreset(controls)).toBe("custom");
  expect(controls.volumeUp).toBe("next");
  expect(controls.volumeDown).toBe("prev");
});

test("book and format settings inherit live global values independently", () => {
  const doc = documentV1({
    version: 1,
    layers: {
      global: { size: 125, ...themes.dark },
      EPUB: { weight: 700 },
      "book-one": { size: 145 },
      "book-two": { size: -1, paper: "url(bad)" },
    },
  });
  expect(resolveProfile(doc, "EPUB", "book-one")).toMatchObject({
    weight: 700,
    size: 145,
    paper: themes.dark.paper,
  });
  expect(resolveProfile(doc, "FB2", "book-two")).toMatchObject({
    weight: 400,
    size: 125,
    paper: themes.dark.paper,
  });
  doc.layers.global = { size: 130 };
  delete doc.layers["book-one"];
  expect(resolveProfile(doc, "EPUB", "book-one")).toMatchObject({ weight: 700, size: 130 });
  expect(() => documentV1({ version: 2 })).toThrow();
});
test("chapter image size defaults to 100% and respects validated reading scopes", () => {
  expect(resolveProfile(documentV1()).headingImageSize).toBe(100);
  const doc = documentV1({
    layers: {
      global: { headingImageSize: 120 },
      EPUB: { headingImageSize: 50 },
      "book-one": { headingImageSize: 200 },
      "book-two": { headingImageSize: 201 },
      "book-three": { headingImageSize: 49 },
    },
  });
  expect(resolveProfile(doc).headingImageSize).toBe(120);
  expect(resolveProfile(doc, "EPUB", "book-one").headingImageSize).toBe(200);
  expect(resolveProfile(doc, "EPUB", "book-two").headingImageSize).toBe(50);
  expect(resolveProfile(doc, "EPUB", "book-three").headingImageSize).toBe(50);
});

test("book CSS defaults on and can be ignored per book", () => {
  const doc = documentV1({
    layers: { global: { ignoreBookCss: "true" }, "book-one": { ignoreBookCss: true } },
  });
  expect(resolveProfile(doc, "EPUB", "book-two").ignoreBookCss).toBe(false);
  expect(
    resolveProfile(documentV1(JSON.parse(JSON.stringify(doc))), "EPUB", "book-one").ignoreBookCss,
  ).toBe(true);
});
test("image fitting and viewer are independent opt-ins across profile layers", () => {
  const doc = documentV1({
    layers: {
      global: { fitImages: "true", enlargeImages: 1 },
      EPUB: { fitImages: true },
      "book-one": { fitImages: false, enlargeImages: true },
    },
  });
  expect(resolveProfile(doc)).toMatchObject({ fitImages: false, enlargeImages: false });
  expect(resolveProfile(doc, "EPUB")).toMatchObject({ fitImages: true, enlargeImages: false });
  expect(
    resolveProfile(documentV1(JSON.parse(JSON.stringify(doc))), "EPUB", "book-one"),
  ).toMatchObject({ fitImages: false, enlargeImages: true });
});
test("widgets and named profiles survive a round trip, rejecting invalid settings", () => {
  const data = documentV1({
    widgets: { clock: { visible: true, opacity: 50, place: "upper", size: 81, color: "#ffdd44" } },
    saved: [{ name: "Lake", profile: { ...themes.sepia, voice: 0, group: 700 } }],
  });
  expect(documentV1(JSON.parse(JSON.stringify(data)))).toEqual(data);
  expect(data.widgets.clock).toMatchObject({
    opacity: 50,
    zones: ["topCenter"],
    overlayZones: ["topCenter"],
    size: 14,
  });
  expect(data.saved[0]?.profile).toEqual(themes.sepia);
});
test("legacy widgets migrate by row and alignment and preserve visibility", () => {
  const { widgets } = documentV1({
    widgets: {
      title: { visible: false },
      page: { place: "header", align: "end" },
      chapter: { place: "footer", align: "start" },
      battery: { visible: true, place: "lower", align: "end" },
    },
  });
  expect(widgets.title.zones).toEqual([]);
  expect(widgets.page.zones).toEqual(["topRight"]);
  expect(widgets.chapter.zones).toEqual(["bottomLeft"]);
  expect(widgets.battery).toMatchObject({ zones: ["bottomRight"], overlayZones: ["bottomRight"] });
  expect(widgets.progress.zones).toEqual(["bottomCenter"]);
});
test("widget zones accept multiple positions, reject duplicates and persist empty choices", () => {
  const { widgets } = documentV1({
    widgets: {
      title: { zones: [] },
      clock: {
        zones: ["bottomRight", "invalid", "topCenter", "topCenter", 1],
        keepVisible: "false",
      },
    },
  });
  expect(widgets.title.zones).toEqual([]);
  expect(widgets.clock).toMatchObject({
    zones: ["topCenter", "bottomRight"],
    overlayZones: ["topRight"],
  });
  expect(documentV1(JSON.parse(JSON.stringify({ widgets }))).widgets).toEqual(widgets);
});
test("overlay selection is optional, independent and preserves prior opt-ins", () => {
  const defaults = documentV1();
  expect(defaults.overlayEnabled).toBe(false);
  expect(defaults.widgets.battery.overlayZones).toEqual(["topRight"]);
  expect(defaults.widgets.position.overlayZones).toEqual(["topRight"]);
  const doc = documentV1({
    widgets: { clock: { zones: ["bottomLeft"], keepVisible: true } },
  });
  expect(doc.overlayEnabled).toBe(true);
  expect(doc.widgets.battery.overlayZones).toEqual([]);
  expect(doc.widgets.clock.overlayZones).toEqual(["bottomLeft"]);
  doc.widgets.clock.overlayZones.length = 0;
  expect(doc.widgets.clock.zones).toEqual(["bottomLeft"]);
  doc.overlayEnabled = false;
  expect(documentV1(doc)).toEqual(doc);
  expect(
    documentV1({
      overlayEnabled: "true",
      widgets: { clock: { zones: [], overlayZones: ["topLeft", "invalid", "topLeft"] } },
    }).widgets.clock.overlayZones,
  ).toEqual(["topLeft"]);
});
test("hiding the reader bars temporarily takes over only the center tap", () => {
  for (const hideBars of [undefined, "false", 1]) {
    expect(documentV1({ controls: { hideBars } }).controls.hideBars).toBe(false);
  }
  const controls = documentV1({ controls: { centerTap: "contents", hideBars: true } }).controls;
  expect(actionFor("centerTap", controls, false)).toBe("toggleBars");
  expect(actionFor("centerTap", controls, true)).toBe("toggleBars");
  expect(actionFor("rightTap", controls, true)).toBe("prev");
  expect(actionFor("doubleTap", controls, false)).toBe("focus");
  controls.hideBars = false;
  expect(actionFor("centerTap", controls, false)).toBe("contents");
});
test("directional input remaps, preserves system chords and ignores unknown actions", () => {
  expect(actionFor("ArrowLeft", defaultControls, true)).toBe("next");
  const c = documentV1({ controls: { ArrowLeft: "last", padA: "noop", edge: 90 } }).controls;
  expect(actionFor("ArrowLeft", c, true)).toBe("last");
  expect(c.padA).toBe("next");
  expect(c.edge).toBe(18);
  expect(keyboard({ ctrlKey: true, code: "KeyF" } as KeyboardEvent)).toBeUndefined();
});
test("sentence and word positions share the flattened UTF-16 offsets", () => {
  const list = [{ text: "Blue 🦉 water." }, { text: "Wind rises. Night falls." }];
  const sentences = cues(list, "speech", 1, "en");
  const words = cues(list, "flash", 1, "en");
  expect(sentences.map((s) => s.text)).toEqual(["Blue 🦉 water.", "Wind rises.", "Night falls."]);
  expect(words[cueIndex(words, sentences[1]?.offset ?? 0)]?.text).toBe("Wind");
  const third = words[2];
  if (!third) throw Error("Missing word");
  expect(delay(third, base)).toBe(600);
  expect(cues(list, "flash", 3, "en").map((c) => c.text)).toEqual([
    "Blue 🦉 water.",
    "Wind rises.",
    "Night falls.",
  ]);
  expect(recognition("crane", "en")[1]).toBe("r");
});
test("in-text pacing follows word boundaries, offsets and pauses independently of flash groups", () => {
  const blocks = [
    { text: "🌙 Eins — zwei! „Drei“" },
    { text: "picture", image: 0 },
    { text: "Noch  einmal." },
  ];
  const words = cues(blocks, "inText", 5, "de");
  expect(words.map((w) => w.text)).toEqual(["Eins", "zwei", "Drei", "Noch", "einmal"]);
  const text = blocks.map((b) => b.text).join("\n");
  for (const word of words)
    expect(text.slice(word.offset, word.offset + word.text.length)).toBe(word.text);
  expect(words.map((w) => delay(w, base))).toEqual([200, 400, 600, 200, 600]);
  expect(words.map((w) => delay(w, { ...base, sentence: false, paragraphPause: false }))).toEqual([
    200, 200, 200, 200, 200,
  ]);
  const doc = documentV1({
    layers: { global: { rapidMode: "bad" }, "book-one": { rapidMode: "inText" } },
  });
  expect(resolveProfile(doc).rapidMode).toBe("flash");
  expect(resolveProfile(doc, "TXT", "book-one").rapidMode).toBe("inText");
});
test("page pauses add two beats only on automatic paged in-text turns", () => {
  const doc = documentV1({
    layers: {
      global: { rapidMode: "inText", pagePause: "invalid" },
      TXT: { pagePause: true },
      "book-one": { pagePause: false },
    },
  });
  const profile = resolveProfile(doc, "TXT");
  const word = { text: "Dunes", offset: 0, end: false, count: 1 };
  expect(resolveProfile(doc).pagePause).toBe(false);
  expect(delay(word, resolveProfile(doc, "TXT", "book-one"), true)).toBe(200);
  expect(rapidFields(profile)).toContain("pagePause");
  expect(delay(word, profile)).toBe(200);
  expect(delay(word, profile, true)).toBe(600);
  expect(delay(word, { ...profile, wpm: 600 }, true)).toBe(300);
  expect(delay({ ...word, end: true }, profile, true)).toBe(1000);
  for (const other of [
    { ...profile, flow: "scroll" },
    { ...profile, rapidMode: "flash" },
  ] as const) {
    expect(rapidFields(other)).not.toContain("pagePause");
    expect(delay(word, other, true)).toBe(200);
  }
});
test("meter waits for observed forward progress before estimating speed", () => {
  const m = new Meter();
  m.reset(0, [{ text: "one two three four" }]);
  expect(m.measure(0, 0).speed).toBeUndefined();
  expect(m.measure(8, 6)).toMatchObject({ speed: 20, remaining: 2 });
});
test("reject malformed and oversized font directories before browser decoding", () => {
  expect(() => validateFont(new ArrayBuffer(fontLimit + 1))).toThrow();
  const bytes = new ArrayBuffer(28),
    v = new DataView(bytes);
  v.setUint32(0, 0x10000);
  v.setUint16(4, 1);
  v.setUint32(24, 100);
  expect(() => validateFont(bytes)).toThrow();
});
