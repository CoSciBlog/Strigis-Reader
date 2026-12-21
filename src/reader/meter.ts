import type { Block } from "./types";
export class Meter {
  private section = -1;
  private offsets: number[] = [];
  private last = 0;
  private moved = 0;
  private seconds = 0;
  private previous = 0;
  reset(index: number, list: Block[]) {
    if (index === this.section) return;
    this.section = index;
    this.offsets = [];
    this.previous = -1;
    let base = 0;
    for (const block of list) {
      if (block.image === undefined)
        for (const m of block.text.matchAll(/\S+/gu)) this.offsets.push(base + m.index);
      base += block.text.length + 1;
    }
  }
  measure(offset: number, seconds: number) {
    let lo = 0,
      hi = this.offsets.length;
    while (lo < hi) {
      const mid = (hi + lo) >> 1;
      if ((this.offsets[mid] ?? 0) < offset) lo = mid + 1;
      else hi = mid;
    }
    const lapse = seconds - this.last;
    if (
      this.previous >= 0 &&
      lapse > 0 &&
      lapse <= 180 &&
      lo > this.previous &&
      lo - this.previous <= 500
    ) {
      this.seconds += lapse;
      this.moved += lo - this.previous;
    }
    if (lo !== this.previous) {
      this.last = seconds;
      this.previous = lo;
    }
    return {
      remaining: this.offsets.length - lo,
      words: this.offsets.length,
      speed: this.seconds >= 5 ? Math.round((this.moved * 60) / this.seconds) : undefined,
    };
  }
}
