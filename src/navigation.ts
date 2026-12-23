import {
  Accessibility,
  BookOpen,
  ChartColumnIncreasing,
  Cloud,
  CodeXml,
  DatabaseBackup,
  Folder,
  Hand,
  HardDrive,
  Heart,
  History,
  House,
  Info,
  Layers,
  Library,
  Palette,
  Radio,
  RefreshCw,
  Settings,
  Shield,
  SlidersHorizontal,
  Volume2,
} from "@lucide/vue";
import { computed, onUnmounted, ref } from "vue";
import { usePreferences } from "./preferences";

export const pages = {
  home: House,
  libraries: Layers,
  collections: Folder,
  favorites: Heart,
  history: History,
  statistics: ChartColumnIncreasing,
  catalogs: Radio,
  connections: Cloud,
  sync: RefreshCw,
  settings: Settings,
  about: Info,
};
export const categories = {
  general: Settings,
  appearance: Palette,
  library: Library,
  reader: BookOpen,
  controls: Hand,
  speech: Volume2,
  sync: RefreshCw,
  backup: DatabaseBackup,
  privacy: Shield,
  storage: HardDrive,
  accessibility: Accessibility,
  advanced: SlidersHorizontal,
  developer: CodeXml,
  licenses: Info,
};
export type Page = keyof typeof pages;
export type Category = keyof typeof categories;
export const pageOrder = Object.keys(pages) as Page[];
export const tabs = ["home", "libraries", "collections", "settings"] as const;
export function useNavigationLayout() {
  const wide = matchMedia("(min-width: 64rem), (horizontal-viewport-segments: 2)");
  const phone = matchMedia("(max-width: 41.99rem)");
  const layout = (): "desktop" | "phone" | "tablet" =>
    wide.matches ? "desktop" : phone.matches ? "phone" : "tablet";
  const current = ref(layout());
  const update = () => {
    current.value = layout();
  };
  for (const media of [wide, phone]) {
    media.addEventListener("change", update);
    onUnmounted(() => media.removeEventListener("change", update));
  }
  return current;
}
export function parseRoute(hash: string, start: Page) {
  const [id, child] = hash.replace(/^#\/?/, "").split("/");
  const page = !id ? start : Object.hasOwn(pages, id) ? (id as Page) : "home";
  const category =
    page === "settings" && child && Object.hasOwn(categories, child) ? (child as Category) : null;
  return { page, category };
}
export function useRoute() {
  const first = usePreferences().settings.start;
  const hash = ref(location.hash);
  const update = () => {
    hash.value = location.hash;
  };
  window.addEventListener("hashchange", update);
  onUnmounted(() => window.removeEventListener("hashchange", update));
  return computed(() => ({ ...parseRoute(hash.value, first), hash: hash.value }));
}
