import { expect, test } from "vitest";
import type { Book, FolderRoot } from "./catalog";
import { folderBooks, folderLevel } from "./folders";
import { folderDownloads } from "./offline";
import { following } from "./transfers";

const roots: FolderRoot[] = [
  { id: "local", name: "Books", network: 0, paths: ["Shelf 10/", "Shelf 2/Empty/"] },
  { id: "cloud", name: "Books", network: 1, paths: [] },
];
function book(id: string, source: string | null, relative: string): Book {
  const location = { folder: relative, source, relative, name: id, managed: 0, missing: 0 };
  return {
    id,
    title: id,
    author: "",
    series: "",
    number: "",
    language: "",
    added: 0,
    cover: null,
    tags: [],
    collections: [],
    favorite: 0,
    preferred: "file",
    files: [
      {
        format: "TXT",
        size: 23,
        id: "file",
        locations:
          source === "cloud"
            ? [
                { ...location, remote: 1 },
                { ...location, cached: 1 },
              ]
            : [location],
      },
    ],
  };
}
const items = [
  book("loose", null, ""),
  book("direct", "local", ""),
  book("first", "local", "Shelf 2/"),
  book("other", "local", "Shelf 20/"),
  book("cached", "cloud", "Shelf 2/Volume 1/"),
];
function level(path: string[], filtered = false) {
  return folderLevel(roots, items, path, "en", filtered, "Folder");
}
test("offline selections match source and exact subtree boundaries and skip local, missing and cached files", () => {
  const online = (id: string, path: string, missing = 0, size = 23) => {
    const row = book(id, "cloud", path);
    const file = row.files[0];
    const location = file?.locations[0];
    if (!file || !location) throw new Error("Missing test location");
    row.files = [{ ...file, id, size, locations: [{ ...location, missing }] }];
    return row;
  };
  const lost = online("lost", "Shelf 2/", 1);
  const nested = online("nested", "Shelf 2/Deep/", 0, -1);
  const shelf = [
    ...items,
    online("a", "Shelf 2/"),
    nested,
    lost,
    online("other", "Shelf 20/"),
    online("b", "Shelf 2/"),
  ];
  const root = folderDownloads(shelf, []);
  expect([...root.keys()]).toEqual(["cloud"]);
  expect(root.get("cloud")?.files).toHaveLength(4);
  expect(folderDownloads(shelf, ["cloud"]).get("Shelf 2")).toEqual({
    files: ["a", "b", "nested"].map((file) => ({ book: file, file })),
    bytes: 46,
    unknownSize: true,
  });
  expect(folderDownloads(shelf, ["cloud", "Shelf 2"]).get("Deep")?.files).toEqual([
    { book: "nested", file: "nested" },
  ]);
  expect(folderDownloads(shelf, ["local"]).size).toBe(0);
});

test("source IDs isolate equal labels and loose files stay at library level", () => {
  const root = level([]);
  expect(root.total).toBe(5);
  expect(root.direct).toEqual([items[0]]);
  expect(root.folders.map((f) => [f.name, f.count])).toEqual([
    ["Books", 3],
    ["Books (2)", 1],
  ]);
  expect(level(["local"]).direct).toEqual([items[1]]);
});
test("a single library root includes loose files alongside its own contents only at the top", () => {
  const local = roots.filter((root) => root.id === "local");
  const loose = book("loose", null, "");
  const unlinked = { ...loose, id: "unlinked", files: [] };
  const direct = book("direct", "local", "");
  const child = book("nested", "local", "Shelf 2/");
  const browse = (...parts: string[]) =>
    folderLevel(
      local,
      [loose, unlinked, direct, child],
      ["local", ...parts],
      "en",
      false,
      "Folder",
      true,
    );
  expect(browse().direct).toEqual([loose, unlinked, direct]);
  expect(browse().total).toBe(4);
  expect(browse("Shelf 2").direct).toEqual([child]);
  expect(browse("Shelf 2").total).toBe(1);
});

test("only direct children appear and empty folders follow active filters", () => {
  expect(level(["local"]).folders.map((f) => f.name)).toEqual(["Shelf 2", "Shelf 10", "Shelf 20"]);
  expect(level(["local", "Shelf 2"]).direct).toEqual([items[2]]);
  expect(level(["local", "Shelf 2"]).folders[0]?.name).toBe("Empty");
  expect(level(["local", "Shelf 2"], true).folders).toEqual([]);
});
test("old paths work before refresh and cache references never double counts", () => {
  const shelf = level(["cloud", "Shelf 2"]);
  expect(shelf.crumbs).toEqual(["Books (2)", "Shelf 2"]);
  expect(shelf.folders).toEqual([
    { name: "Volume 1", key: "Volume 1", network: false, count: 1, preview: items[4] },
  ]);
  expect(level(["cloud", "Shelf 2", "Volume 1"]).direct).toEqual([items[4]]);
});

test("the first book in shelf order supplies the cover even when only a later cover is cached", () => {
  const first = book("one", "cloud", "Series/");
  const covered = { ...book("two", "cloud", "Series/"), cover: "image" };
  const series = (books: Book[]) =>
    folderLevel(roots, books, ["cloud"], "en", true, "Folder").folders[0];
  expect(series([first, covered])).toMatchObject({ count: 2, preview: first });
  expect(series([covered, first])?.preview).toBe(covered);
  expect(series([covered])?.preview).toBe(covered);
});

test("direct books take precedence over descendants at source and subfolder levels", () => {
  const nested = book("A", "local", "Shelf 2/Sub/");
  const direct = book("B", "local", "Shelf 2/");
  const root = book("C", "local", "");
  const preview = (books: Book[], path: string[]) =>
    folderLevel(roots, books, path, "en", true, "Folder").folders[0]?.preview;
  expect(preview([nested, direct, root], [])).toBe(root);
  expect(preview([nested, direct, root], ["local"])).toBe(direct);
  expect(preview([nested, direct], [])).toBe(nested);
  expect(preview([nested], ["local"])).toBe(nested);
  expect(level(["local", "Shelf 2"]).folders[0]?.preview).toBeUndefined();
});

test("folder membership isolates sources and siblings and includes each descendant only once", () => {
  const shelf = [
    ...items,
    book("volume", "local", "Shelf 2/Volume 1/"),
    book("sibling", "cloud", "Shelf 20/"),
  ];
  const ids = (...path: string[]) => folderBooks(shelf, path).map((b) => b.id);
  expect(ids("local", "Shelf 2")).toEqual(["first", "volume"]);
  expect(ids("cloud", "Shelf 2")).toEqual(["cached"]);
  expect(ids("local")).toEqual(["direct", "first", "other", "volume"]);
  expect(ids("local", "Shelf 2", "Empty")).toEqual([]);
  expect(ids()).toEqual([]);
});

test("series preloading uses numeric order and only the next two or three distinct volumes", () => {
  function volume(number: string, cached = false, series = "Moon") {
    const row = book(number, "cloud", "");
    if (!cached) row.files[0]?.locations.pop();
    return { ...row, number, series };
  }
  const shelf = [
    volume("10"),
    volume("3"),
    volume("4", true),
    volume("3,5"),
    volume("3,5"),
    volume("3.1", false, "Sun"),
    volume("13"),
  ];
  expect(following(shelf, "3", 2).map((f) => f.book)).toEqual(["3,5"]);
  expect(following(shelf, "3", 3).map((f) => f.book)).toEqual(["3,5", "10"]);
  expect(following(shelf, "3", 0)).toEqual([]);
  expect(following([volume("1", false, ""), volume("2", false, "")], "1", 2)).toEqual([]);
});
