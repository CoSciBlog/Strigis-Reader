import type { Book, FolderRoot } from "./catalog";

export interface FolderItem {
  key: string;
  name: string;
  network: boolean;
  count: number;
  preview?: Book;
}

// Assign the complete indexed subtree, independent of filters or pagination.
// A book with multiple matching locations (including a cache) appears once.
export function folderBooks(books: Book[], [source, ...parts]: string[]) {
  if (!source) return [];
  const prefix = parts.length ? `${parts.join("/")}/` : "";
  return books.filter((book) =>
    book.files.some((file) =>
      file.locations.some(
        (loc) => loc.source === source && (loc.relative ?? "").startsWith(prefix),
      ),
    ),
  );
}

// The first segment is a source ID. Labels can contain slashes or collide.
// Later segments are relative display names, never file or server locators.
export function folderLevel(
  roots: FolderRoot[],
  books: Book[],
  path: string[],
  locale: string,
  filtered: boolean,
  unnamed: string,
  singleRoot = false,
) {
  const sources = new Map<string, FolderItem>();
  const names = new Map<string, number>();
  for (const root of roots) {
    const label = root.name || unnamed;
    const index = (names.get(label) ?? 0) + 1;
    names.set(label, index);
    sources.set(root.id, {
      key: root.id,
      name: index === 1 ? label : `${label} (${index})`,
      network: !!root.network,
      count: 0,
    });
  }
  const [source, ...parts] = path;
  const prefix = parts.length ? `${parts.join("/")}/` : "";
  const children = new Map<string, FolderItem>();
  const direct: Book[] = [];
  // Books arrive in shelf order. Prefer the first book in the folder itself,
  // falling back to the first matching descendant for a folder of subfolders.
  const descendants = new Map<FolderItem, Book>();
  function include(item: FolderItem, book: Book, inside: boolean) {
    if (inside) item.preview ??= book;
    else if (!descendants.has(item)) descendants.set(item, book);
  }
  function child(relative: string) {
    if (!relative.startsWith(prefix)) return;
    const key = relative.slice(prefix.length).split("/", 1)[0];
    if (!key) return;
    let item = children.get(key);
    if (!item) {
      item = { key, name: key, network: false, count: 0 };
      children.set(key, item);
    }
    return item;
  }
  if (!filtered && source) {
    for (const entry of roots.find((root) => root.id === source)?.paths ?? []) child(entry);
  }
  let total = 0;
  const atLibrary = !source || (singleRoot && !parts.length);
  for (const book of books) {
    let here = atLibrary && book.files.every((file) => !file.locations.length);
    const seen = new Set<FolderItem>();
    for (const file of book.files) {
      for (const loc of file.locations) {
        if (!loc.source || !sources.has(loc.source)) {
          if (atLibrary) here = true;
        } else if (!source) {
          const root = sources.get(loc.source);
          if (root) {
            seen.add(root);
            include(root, book, !loc.relative);
          }
        } else if (loc.source === source) {
          const relative = loc.relative ?? "";
          if (relative === prefix) here = true;
          else {
            const next = child(relative);
            if (next) {
              seen.add(next);
              include(next, book, relative === `${prefix}${next.key}/`);
            }
          }
        }
      }
    }
    // A cached copy and its remote original belong to the same book.
    for (const item of seen) item.count++;
    if (here || seen.size) total++;
    if (here) direct.push(book);
  }
  const compare = new Intl.Collator(locale, { numeric: true }).compare;
  const folders = Array.from((source ? children : sources).values())
    .filter((entry) => !filtered || entry.count)
    .sort((a, b) => compare(a.name, b.name));
  for (const [item, first] of descendants) item.preview ??= first;
  const crumbs = source ? [sources.get(source)?.name ?? unnamed, ...parts] : [];
  return { folders, direct, crumbs, total };
}
