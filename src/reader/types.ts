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
}
export interface Block {
  text: string;
  heading?: boolean;
  image?: number;
}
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
export class Source {
  constructor(readonly info: Publication) {}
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
}
export const flowing = { layouts: ["paged", "scroll"] as Layout[], search: true, selection: true };
export const fixed = { layouts: ["single", "spread", "scroll"] as Layout[], selection: false };
