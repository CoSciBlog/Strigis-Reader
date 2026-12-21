import { invoke } from "@tauri-apps/api/core";
import type { Checkpoint } from "../activity/clock";
import { adapter } from "./registry";
import {
  type Adapter,
  type Anchor,
  type Block,
  check,
  type Publication,
  type Result,
  Source,
} from "./types";

let current: Engine | undefined;
export function readerCache(clear = false) {
  return current?.cacheBytes(clear) ?? 0;
}
export class Engine {
  readonly controller = new AbortController();
  private session?: Source;
  private adapter?: Adapter;
  private cache = new Map<number, Block[]>();
  private pending: Promise<void> = Promise.resolve();
  private renderTask?: AbortController;
  private searchTask?: AbortController;
  openTime = 0;
  renderTime = 0;
  failures = 0;
  constructor(
    public book: string,
    public file: string,
  ) {}
  get source() {
    if (!this.session) throw Error("cancelled");
    return this.session;
  }
  get active() {
    if (!this.adapter) throw Error("cancelled");
    return this.adapter;
  }
  get cached() {
    return this.cache.size;
  }
  cacheBytes(clear: boolean) {
    if (clear) this.cache.clear();
    let bytes = 0;
    const encoder = new TextEncoder();
    for (const list of this.cache.values())
      for (const block of list) bytes += encoder.encode(block.text).byteLength;
    return bytes;
  }
  async open() {
    if (current) await current.close();
    current = this;
    const start = performance.now();
    const info = await invoke<Publication>("open_reader", { book: this.book, file: this.file });
    if (this.controller.signal.aborted) {
      await invoke("close_reader", { token: info.token });
      throw Error("cancelled");
    }
    this.session = new Source(info);
    const loaded = await adapter(this.source, this.controller.signal);
    if (this.controller.signal.aborted) {
      loaded.close();
      throw Error("cancelled");
    }
    this.adapter = loaded;
    if (!loaded.sections.length) throw Error("invalid");
    this.openTime = performance.now() - start;
    const anchor = info.anchor;
    return {
      index: Math.max(
        0,
        loaded.sections.findIndex((s) => s.key === anchor?.key),
      ),
      anchor,
    };
  }
  async blocks(index: number, signal: AbortSignal) {
    check(signal);
    const hit = this.cache.get(index);
    if (hit) return hit;
    const list = await this.active.text?.(index, signal);
    check(signal);
    if (!list || list.length > 12000) throw Error("limit");
    if (this.cache.size >= (this.source.info.cacheSections ?? 3))
      this.cache.delete(this.cache.keys().next().value as number);
    this.cache.set(index, list);
    return list;
  }
  async render<T>(job: (signal: AbortSignal) => Promise<T>) {
    this.renderTask?.abort();
    const controller = new AbortController();
    this.renderTask = controller;
    const start = performance.now();
    try {
      const result = await job(controller.signal);
      check(controller.signal);
      this.renderTime = performance.now() - start;
      return result;
    } catch (e) {
      if (controller.signal.aborted) return;
      this.failures++;
      throw e;
    }
  }
  stopSearch() {
    this.searchTask?.abort();
  }
  async find(query: string): Promise<Result[]> {
    this.stopSearch();
    this.searchTask = new AbortController();
    const signal = this.searchTask.signal;
    const hits: Result[] = [];
    const needle = query.trim().toLowerCase();
    if (!needle || !this.active.search) return hits;
    for (let index = 0; index < this.active.sections.length; index++) {
      check(signal);
      let offset = 0;
      for (const block of await this.blocks(index, signal)) {
        const lower = block.text.toLowerCase();
        for (
          let at = lower.indexOf(needle);
          at !== -1;
          at = lower.indexOf(needle, at + needle.length)
        ) {
          hits.push({
            index,
            offset: offset + at,
            excerpt: block.text.slice(Math.max(0, at - 28), at + needle.length + 34),
          });
          if (hits.length === 100) return hits;
        }
        offset += block.text.length + 1;
      }
      if (index % 5 === 0) await new Promise((r) => setTimeout(r, 0));
    }
    check(signal);
    return hits;
  }
  save(anchor: Anchor, fraction: number, checkpoint: Checkpoint) {
    const token = this.source.info.token;
    const data = { ...checkpoint, adapter: this.active.name };
    const persist = () =>
      invoke<void>("reader_save", { token, anchor, fraction, checkpoint: data });
    this.pending = this.pending
      .catch(() => {})
      .then(async () => {
        try {
          await persist();
        } catch (reason) {
          if (reason !== "database") throw reason;
          // The same session revision is safe to retry after an ambiguous failure.
          await new Promise((resolve) => setTimeout(resolve, 200));
          await persist();
        }
      });
    return this.pending;
  }
  drain() {
    return this.pending;
  }
  async close() {
    if (this.controller.signal.aborted) return;
    this.controller.abort();
    this.renderTask?.abort();
    this.stopSearch();
    this.adapter?.close();
    this.cache.clear();
    if (current === this) current = undefined;
    try {
      await this.pending;
    } finally {
      await invoke("close_reader", { token: this.session?.info.token ?? null });
    }
  }
}
