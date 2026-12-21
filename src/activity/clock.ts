import type { Anchor } from "../reader/types";
import type { Measurement, Mode, State } from "./data";

export interface Point {
  anchor: Anchor;
  fraction: number;
  section: number;
  word: number;
  fixed: boolean;
  mode: Mode;
}
export type Checkpoint = Measurement & { section: number };
type Save = (point: Point, data: Checkpoint) => void;
const idleLimit = 120_000;
const interval = 15_000;

// Charge only contiguous foreground time. A discontinuity ends the old session
// at its last observed tick, even on a system where the monotonic clock sleeps.
export class ReadingClock {
  private session?: Measurement;
  private point?: Point;
  private last = 0;
  private mono = 0;
  private lastInput = 0;
  private lastWrite = 0;
  private lastMove = 0;
  private sleeping = false;
  constructor(
    private save: Save,
    private uuid = () => crypto.randomUUID() as string,
  ) {}
  private write(state: State) {
    const s = this.session;
    if (!s || !this.point) return;
    this.lastWrite = this.last;
    s.revision++;
    this.save(this.point, { ...s, state, section: this.point.section });
    if (state !== "active") this.session = undefined;
  }
  sample(now = Date.now(), mono = performance.now()) {
    if (!this.session) return;
    const gap = now - this.last;
    if (gap < 0 || gap > 30_000 || Math.abs(mono - this.mono - gap) > 3000) {
      this.write("sleep");
      return;
    }
    this.last = Math.min(now, this.lastInput + idleLimit);
    this.mono = mono;
    this.session.active = this.last - this.session.started;
    if (this.last >= this.lastInput + idleLimit) this.write("idle");
    else if (now - this.lastWrite >= interval) this.write("active");
  }
  interact(now = Date.now(), mono = performance.now()) {
    if (this.sleeping || !this.point) return;
    this.sample(now, mono);
    this.lastInput = now;
    if (!this.session) {
      this.last = this.lastWrite = this.lastMove = now;
      this.mono = mono;
      this.session = {
        id: this.uuid(),
        started: now,
        active: 0,
        revision: 0,
        mode: this.point.mode,
        state: "active",
        words: 0,
        pages: 0,
        initial: this.point.anchor,
      };
      this.write("active");
    }
  }
  move(point: Point, now = Date.now(), mono = performance.now()) {
    const old = this.point;
    this.sample(now, mono);
    if (old && old.mode !== point.mode) this.write("switch");
    const s = this.session;
    if (s && old && (point.word !== old.word || point.section !== old.section)) {
      const lapse = now - this.lastMove;
      const delta = point.word - old.word;
      if (point.fixed && point.section === old.section + 1 && lapse >= 1000) s.pages++;
      if (
        !point.fixed &&
        point.section === old.section &&
        delta > 0 &&
        delta <= 500 &&
        delta <= lapse / 60 + 3
      )
        s.words += delta;
      this.lastMove = now;
    }
    this.point = point;
    if (!old || point.mode !== old.mode) this.interact(now, mono);
  }
  flush(
    state: "active" | "background" | "closed" = "active",
    now = Date.now(),
    mono = performance.now(),
  ) {
    this.sample(now, mono);
    if (state !== "active") this.sleeping = true;
    if (state !== "active" || this.lastWrite !== now || this.session?.revision === 1)
      this.write(state);
  }
  resume(now = Date.now(), mono = performance.now()) {
    if (!this.sleeping) return;
    this.sleeping = false;
    this.interact(now, mono);
  }
}
