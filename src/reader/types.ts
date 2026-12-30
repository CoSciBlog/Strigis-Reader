import { invoke } from "@tauri-apps/api/core";

export interface Anchor {
  key: string;
  offset: number;
  ratio: number;
}
export interface Section {
  key: string;
  title: string;
}
export interface Publication {
  token: string;
  cacheSections?: number;
  format: string;
  sections: Section[];
  images: string[];
  styles?: [string, string][];
  size: number;
  anchor: Anchor | null;
}
export type Layout = "paged" | "scroll" | "single" | "spread";
export type Fit = "width" | "height" | "screen";
export interface Settings {
  layout: Layout;
  size: number;
  rtl: boolean;
  zoom: number;
  fit: Fit;
  fitImages: boolean;
  ignoreBookCss: boolean;
  enlargeImages: boolean;
  imageLabel: string;
}
export interface TableCell {
  text: string;
  header: boolean;
  columns: number;
  rows: number;
}
export type Visual =
  | { kind: "image"; index: number; alt: string }
  | { kind: "table"; caption: string; rows: TableCell[][] }
  | { kind: "pre"; text: string };
export interface Block {
  text: string;
  style?: BookStyle;
  runs?: { start: number; style: BookStyle; semantic: BookStyle }[];
  heading?: boolean;
  image?: number;
  /** Percentage of the heading's content width, independent of text styles. */
  headingWidth?: number;
  /** Logical blocks sharing a line of prose or a heading with an image. */
  inlineGroup?: number;
  presentation?: { visual: Visual; blocks: number };
}
export type BookStyle = Partial<
  Record<
    | "textAlign"
    | "textIndent"
    | "marginTop"
    | "marginBottom"
    | "marginLeft"
    | "marginRight"
    | "paddingLeft"
    | "paddingRight"
    | "paddingTop"
    | "paddingBottom"
    | "fontSize"
    | "fontWeight"
    | "fontStyle"
    | "fontVariant"
    | "textDecoration"
    | "verticalAlign"
    | "textTransform"
    | "letterSpacing"
    | "lineHeight",
    string
  >
>;
export interface Adapter {
  name: string;
  sections: Section[];
  layouts: Layout[];
  search: boolean;
  selection: boolean;
  text?: (index: number, signal: AbortSignal) => Promise<Block[]>;
  page?: (index: number, signal: AbortSignal) => Promise<HTMLCanvasElement>;
  close: () => void;
}
export interface Result {
  index: number;
  offset: number;
  excerpt: string;
}
export function check(signal: AbortSignal) {
  if (signal.aborted) throw new DOMException("", "AbortError");
}
export const imageLimits = { icon: 256, inline: 1100, fitted: 2200, viewer: 3072 };
type ImageSize = [number, number] | null;
export function paintImage(
  canvas: HTMLCanvasElement,
  image: ImageBitmap | HTMLCanvasElement,
  limit: number,
) {
  const factor = Math.min(1, limit / Math.max(image.width, image.height));
  canvas.width = Math.max(1, Math.round(image.width * factor));
  canvas.height = Math.max(1, Math.round(image.height * factor));
  const context = canvas.getContext("2d");
  if (!context) throw Error("invalid");
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
}
export class Source {
  constructor(readonly info: Publication) {}
  private sizes = new Map<number, ImageSize>();
  async imageSizes(blocks: Block[], signal: AbortSignal) {
    const missing = new Set<number>();
    for (const { image } of blocks)
      if (image !== undefined && !this.sizes.has(image)) missing.add(image);
    if (missing.size) {
      const indices = [...missing];
      const sizes = await invoke<ImageSize[]>("reader_image_sizes", {
        token: this.info.token,
        indices,
      });
      check(signal);
      for (const [i, index] of indices.entries()) this.sizes.set(index, sizes[i] ?? null);
    }
    return this.sizes;
  }
  async part(index: number, signal: AbortSignal, asset = false) {
    check(signal);
    const data = await invoke<ArrayBuffer>("reader_part", { token: this.info.token, index, asset });
    check(signal);
    return new Uint8Array(data);
  }
  async whole(signal: AbortSignal) {
    const bytes = new Uint8Array(this.info.size);
    for (let i = 0; i < this.info.sections.length; i++)
      bytes.set(await this.part(i, signal), i * 1048576);
    return bytes;
  }
  async bitmap(index: number, signal: AbortSignal) {
    const blob = new Blob([await this.part(index, signal, true)], { type: "image/jpeg" });
    const bitmap = await createImageBitmap(blob);
    if (signal.aborted) {
      bitmap.close();
      check(signal);
    }
    return bitmap;
  }
  async drawImage(canvas: HTMLCanvasElement, index: number, signal: AbortSignal, limit: number) {
    const bitmap = await this.bitmap(index, signal);
    try {
      check(signal);
      paintImage(canvas, bitmap, limit);
    } finally {
      bitmap.close();
    }
  }
}
export const flowing = { layouts: ["paged", "scroll"] as Layout[], search: true, selection: true };
export const fixed = { layouts: ["single", "spread", "scroll"] as Layout[], selection: false };
