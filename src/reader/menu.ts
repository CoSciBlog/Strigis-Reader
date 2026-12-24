import {
  Activity,
  AudioLines,
  Bookmark,
  Expand,
  Focus,
  Gauge,
  List,
  Search,
  SlidersHorizontal,
} from "@lucide/vue";

export const menuItems = {
  contents: { label: "read.contents", icon: List },
  find: { label: "read.find", icon: Search },
  layout: { label: "read.layout", icon: SlidersHorizontal },
  rapid: { label: "studio.rapid", icon: Gauge },
  metrics: { label: "read.metrics", icon: Activity },
  marks: { label: "read.marks", icon: Bookmark },
  focus: { label: "act.focus", icon: Focus },
  full: { label: "act.full", icon: Expand },
  listen: { label: "speech", icon: AudioLines },
} as const;
export type MenuItem = keyof typeof menuItems;
export const menuAreas = ["top", "side"] as const;
export type MenuArea = (typeof menuAreas)[number];
export type ReaderMenu = Record<MenuArea, MenuItem[]>;

const defaults: ReaderMenu = {
  top: ["contents", "find", "layout", "rapid", "metrics"],
  side: ["marks", "focus", "full", "listen"],
};

// Keep each command reachable exactly once, including after an upgrade.
export function readerMenu(saved: Record<string, unknown> = {}): ReaderMenu {
  const menu: ReaderMenu = { top: [], side: [] };
  const remaining = new Set([...defaults.top, ...defaults.side]);
  for (const area of menuAreas) {
    const items = saved[area];
    if (!Array.isArray(items)) continue;
    for (const id of items) if (remaining.delete(id)) menu[area].push(id);
  }
  for (const area of menuAreas) {
    menu[area].push(...defaults[area].filter((id) => remaining.has(id)));
  }
  return menu;
}
