import { invoke } from "@tauri-apps/api/core";
import type { Status } from "./activity/data";
export interface Named {
  id: string;
  name: string;
}
export interface Collection extends Named {
  bookCount: number;
}
export interface Library extends Named {
  collections?: Collection[];
  bookCount?: number;
  copy: number;
  recursive: number;
  folderView?: number;
  evictFinished?: number;
  refreshOnStart?: number;
  hasSources?: number;
  network?: NetworkSource[];
  catalogs?: Named[];
  systemSmb?: boolean;
}
export type DriveProvider = "onedrive" | "googledrive" | "dropbox";
export type NetworkProvider = "nextcloud" | "webdav" | "ftp" | "smb" | DriveProvider;
export interface NetworkSource extends Named {
  provider: NetworkProvider;
}
export interface NetworkConfig {
  provider: NetworkProvider;
  server: string;
  path: string;
  user: string;
  password: string;
  allowPlainFtp: boolean;
}
export type NetworkInput = NetworkConfig | { connection: string; path: string };
export interface CloudConnection extends NetworkSource {
  uses: number;
  canSync: number;
}
export function listConnections() {
  return catalog<CloudConnection[]>({ op: "connections" });
}
export type InitialSource =
  { kind: "folder"; ticket: string } | { kind: "network"; name: string; config: NetworkInput };
export interface LibraryPreview {
  ticket: string;
  parent: string;
  folders: string[];
}
export interface LibrarySelection {
  ticket: string;
  prefix: boolean;
  folders: string[];
}
export interface FolderRoot extends Named {
  network: number;
  paths: string[];
}
export interface Location {
  source?: string | null;
  relative?: string;
  folder: string;
  name: string;
  managed: number;
  remote?: number;
  cached?: number;
  missing: number;
}
export interface Edition {
  id: string;
  size: number;
  format: string;
  locations: Location[];
}
export const fields = [
  "title",
  "author",
  "series",
  "number",
  "language",
  "publisher",
  "date",
  "identifier",
  "genres",
  "tags",
  "description",
  "custom",
] as const;
export type Metadata = Record<(typeof fields)[number], string>;
export interface Book
  extends Pick<Metadata, "title" | "author" | "series" | "number" | "language"> {
  id: string;
  added: number;
  preferred: string;
  favorite: number;
  status?: Status | null;
  progress?: number | null;
  cover: string | null;
  tags: string[];
  collections: string[];
  files: Edition[];
}
export type Candidate = Pick<Book, "id" | "title" | "author">;
export interface ShelfBook extends Pick<Book, "id" | "title" | "cover" | "progress"> {
  library: string;
  remoteFile: string | null;
}
export interface Results {
  roots?: FolderRoot[];
  items: Book[];
}
export interface ResumeBook {
  id: string;
  library: string;
  file: string;
  title: string;
  progress: number;
}
export function readingLink(book: ResumeBook) {
  return `#libraries/${book.library}/${book.id}/read/${book.file}`;
}
export interface DownloadPolicy {
  parallel: number;
  retries: number;
  wifi: boolean;
  reserve: number;
  days: number;
  interval: number;
  ahead: number;
  limits: Record<string, number>;
}
export type NetworkKind = "wifi" | "offline" | "wired" | "mobile";
export interface OfflineState {
  pins: { library: string; source: string; folder: string; name: string }[];
  network: NetworkKind;
  policy: DownloadPolicy;
  used: Record<string, number>;
}
export interface DownloadFile {
  size?: number;
  book: string;
  file: string;
}
export interface Progress {
  received?: number;
  retries?: number;
  downloadTotal?: number;
  startup?: boolean;
  networkError?: string;
  busy: boolean;
  cancelled: boolean;
  visited: number;
  added: number;
  duplicates: number;
  unchanged: number;
  missing: number;
  denied: number;
  failed: number;
  invalid: number;
  unsupported: number;
  artwork: number;
  reloaded: number;
}
export type ScanMode = "files" | "folder" | "refresh" | "rescan";
export type Action =
  | { op: "connections" }
  | { op: "saveConnection"; name: string; config: NetworkConfig }
  | { op: "renameConnection"; id: string; name: string }
  | { op: "removeConnection"; id: string }
  | { op: "localAccess" }
  | { op: "drivePick"; provider: DriveProvider }
  | { op: "driveLogin"; provider: DriveProvider; client: string; secret: string }
  | { op: "driveFinish"; ticket: string; code: string }
  | { op: "driveCancel"; ticket: string }
  | { op: "browseNetwork"; config: NetworkInput }
  | { op: "connectNetwork"; library: string; name: string; config: NetworkInput }
  | { op: "disconnectNetwork"; library: string; source: string }
  | { op: "create"; name: string }
  | { op: "pickFolder" }
  | { op: "previewLibraries"; source: InitialSource }
  | { op: "discardPreview"; ticket: string }
  | ({ op: "createLibraries" } & LibrarySelection)
  | { op: "refreshLibraries"; libraries: string[]; rescan?: boolean }
  | { op: "discardFolder"; ticket: string }
  | { op: "setCatalogs"; library: string; catalogs: string[] }
  | {
      op: "createWithSource";
      name: string;
      source: InitialSource | { kind: "opds"; catalogs: string[] };
    }
  | { op: "renameCollection"; id: string; name: string }
  | { op: "collectionBooks"; library: string; id: string }
  | { op: "candidates"; id: string }
  | { op: "collection"; name: string; library: string }
  | { op: "readTarget"; library: string; book: string }
  | { op: "remove" | "books"; library: string }
  | { op: "deleteCollection" | "image"; id: string }
  | { op: "networkCover"; book: string; file: string }
  | { op: "offlineState" | "networkKind" | "cleanOffline" | "offlinePlan" }
  | { op: "saveOffline"; policy: DownloadPolicy }
  | { op: "offlinePin"; source: string; folder: string; enabled: boolean }
  | { op: "cacheFiles"; library: string; files: DownloadFile[] }
  | { op: "list" | "status" | "cancel" | "cancelStartup" | "home" | "resume" }
  | { op: "scan"; library: string; mode: ScanMode | "startup" }
  | { op: "relink"; file: string }
  | {
      op: "configure";
      library: string;
      name: string;
      recursive: boolean;
      folderView: boolean;
      rootPins: Record<string, boolean>;
      copy: boolean;
      evictFinished: boolean;
      refreshOnStart: boolean;
    }
  | { op: "save"; book: string; data: Metadata }
  | { op: "prefer"; book: string; file: string }
  | { op: "details" | "reset" | "cover"; book: string }
  | { op: "favorite"; books: string[]; enabled: boolean }
  | { op: "assign"; books: string[]; collection: string; enabled: boolean };
export function catalog<T = void>(request: Action) {
  return invoke<T>("library", { request });
}
export function missing(file: Edition) {
  return file.locations.every((loc) => loc.missing);
}
export function networkState(file: Edition) {
  if (file.locations.some((loc) => !loc.missing && loc.cached)) return "cached";
  if (file.locations.some((loc) => !loc.missing && loc.remote))
    return file.locations.some((loc) => !loc.missing && !loc.remote) ? "cached" : "remote";
  return undefined;
}
export function formats(book: Book) {
  return book.files.map((f) => f.format).join(" · ");
}
export function folders(book: Book) {
  return book.files.flatMap((f) => f.locations.map((l) => l.folder || "/"));
}
export interface Filters {
  search: string;
  format: string;
  collection: string;
  folder: string;
  sort: string;
  favorite: boolean;
  lost: boolean;
  series: string;
  tag: string;
}
export function selectBooks(books: Book[], filters: Filters, locale: string) {
  const query = filters.search.trim().toLocaleLowerCase(locale);
  const result = books.filter((book) => {
    const { folder, format, favorite, lost, collection, series, tag } = filters;
    return (
      (!format || book.files.some((f) => f.format === format)) &&
      (!favorite || book.favorite) &&
      (!lost || book.files.some(missing)) &&
      (!folder || folders(book).includes(folder)) &&
      (!collection || book.collections.includes(collection)) &&
      (!series || book.series === series) &&
      (!tag || book.tags.includes(tag)) &&
      (!query ||
        [
          book.title,
          book.author,
          book.series,
          ...book.tags,
          ...book.files.flatMap((f) => f.locations.map((l) => l.name)),
        ]
          .join(" ")
          .toLocaleLowerCase(locale)
          .includes(query))
    );
  });
  const compare = new Intl.Collator(locale, { numeric: true, sensitivity: "base" }).compare;
  if (filters.sort !== "added") {
    result.sort((a, b) => {
      if (filters.sort === "series") {
        const order = compare(a.series, b.series) || compare(a.number, b.number);
        if (order) return order;
      }
      if (filters.sort === "author") {
        const order = compare(a.author, b.author);
        if (order) return order;
      }
      return compare(a.title, b.title);
    });
  }
  return result;
}
