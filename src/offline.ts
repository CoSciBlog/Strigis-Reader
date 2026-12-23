import { type Book, type DownloadFile, networkState } from "./catalog";

export interface FolderDownload {
  files: DownloadFile[];
  bytes: number;
  unknownSize: boolean;
}

// Build a snapshot from the whole shelf, independent of filters or pagination.
// Group siblings so the native downloader can reuse each directory listing.
export function folderDownloads(books: Book[], [source, ...parts]: string[]) {
  const prefix = parts.length ? `${parts.join("/")}/` : "";
  const groups = new Map<
    string,
    { paths: Map<string, DownloadFile[]>; bytes: number; unknownSize: boolean }
  >();
  for (const book of books) {
    for (const file of book.files) {
      if (networkState(file) !== "remote") continue;
      const loc = file.locations.find(
        (l) =>
          l.remote &&
          !l.missing &&
          l.source &&
          (!source || (l.source === source && (l.relative ?? "").startsWith(prefix))),
      );
      if (!loc?.source) continue;
      const relative = loc.relative ?? "";
      const key = source ? relative.slice(prefix.length).split("/", 1)[0] : loc.source;
      if (!key) continue;
      let plan = groups.get(key);
      if (!plan) {
        plan = { paths: new Map(), bytes: 0, unknownSize: false };
        groups.set(key, plan);
      }
      const { paths } = plan;
      const siblings = paths.get(relative) ?? [];
      siblings.push({ book: book.id, file: file.id });
      paths.set(relative, siblings);
      if (file.size > 0) plan.bytes += file.size;
      else plan.unknownSize = true;
    }
  }
  const folders = new Map<string, FolderDownload>();
  for (const [key, { paths, bytes, unknownSize }] of groups) {
    folders.set(key, { files: [...paths.values()].flat(), bytes, unknownSize });
  }
  return folders;
}
