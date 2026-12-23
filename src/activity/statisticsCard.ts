import { type Book, catalog, formats, networkState } from "../catalog";
import type { CardWidth } from "../preferences";
import { duration } from "./format";
import type { Summary } from "./statistics";

export function weekdays(days: Summary["days"]) {
  const values = Array<number>(7).fill(0);
  for (const [date, ms] of Object.entries(days)) {
    const index = (new Date(`${date}T12:00:00`).getDay() + 6) % 7;
    values[index] = (values[index] ?? 0) + ms;
  }
  return values;
}

export async function loadArtwork(book: Book) {
  const file = book.files.find((f) => f.id === book.preferred);
  const url = book.cover
    ? await catalog<string | null>({ op: "image", id: book.cover })
    : file && networkState(file) === "remote"
      ? await catalog<string | null>({ op: "networkCover", book: book.id, file: file.id })
      : null;
  if (!url?.startsWith("data:image/")) return;
  const image = new Image();
  image.src = url;
  await image.decode();
  return image;
}

const designs = {
  violet: ["#221c3c", "#583595", "#faf8ff", "#57369a", "#a88adc", "#e8ddff"],
  forest: ["#082e2f", "#006754", "#f0faf4", "#076553", "#70b6a4", "#bdf8dd"],
  sunset: ["#502143", "#b63f30", "#fff6e8", "#9e3629", "#df8967", "#ffebbc"],
} as const;
export type Design = keyof typeof designs;
interface Options {
  design?: Design;
  width: CardWidth;
  summary: Summary;
  locale: string;
  period: string;
  t: (key: string) => string;
  book?: Book;
  scope?: string;
  cover?: HTMLImageElement;
}

// Compose from public labels and aggregate values only. No UI screenshots,
// filenames, raw sessions, source paths, notes or embedded image metadata.
export function renderCard({
  design = "violet",
  width,
  summary: s,
  locale,
  period,
  t,
  book,
  scope,
  cover,
}: Options) {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = width * 1.25;
  const context = canvas.getContext("2d");
  if (!context) throw Error("canvas");
  const ctx = context;
  ctx.scale(width / 1080, width / 1080);
  const [start, end, paper, purple, accent, lavender] = designs[design];
  const ink = "#29233e",
    muted = "#615971",
    white = "#fff";
  const bg = ctx.createLinearGradient(0, 0, 1080, 620);
  bg.addColorStop(0, start);
  bg.addColorStop(1, end);
  ctx.fillStyle = paper;
  ctx.fillRect(0, 0, 1080, 1350);
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, 1080, 600);
  ctx.strokeStyle = "#ffffff16";
  ctx.lineWidth = 2;
  for (let i = 0; i < 7; i++) {
    ctx.beginPath();
    if (design === "forest") {
      ctx.moveTo(500 + i * 60, 0);
      ctx.lineTo(1080, 580 - i * 60);
    } else if (design === "sunset") {
      ctx.arc(540, 600, 300 + i * 42, Math.PI, Math.PI * 2);
    } else ctx.arc(1070, 10, 180 + i * 32, 0, Math.PI * 2);
    ctx.stroke();
  }
  const lines: string[] = [];
  function text(
    value: string,
    x: number,
    y: number,
    size: number,
    color: string,
    max: number,
    weight = 500,
    align: CanvasTextAlign = "left",
    serif = false,
  ) {
    ctx.textAlign = align;
    ctx.fillStyle = color;
    ctx.font = `${weight} ${size}px ${serif ? "Georgia, serif" : "system-ui, sans-serif"}`;
    // Long localized durations and large counts must retain their units.
    if (weight >= 700 && !serif && ctx.measureText(value).width > max) {
      ctx.font = `${weight} ${Math.floor((size * max) / ctx.measureText(value).width)}px system-ui, sans-serif`;
    }
    const chars = Array.from(value.slice(0, 500).replace(/\s+/gu, " ").trim());
    let clipped = chars.length < value.trim().length && value.length > 500;
    while (chars.length && ctx.measureText(chars.join("") + (clipped ? "…" : "")).width > max) {
      chars.pop();
      clipped = true;
    }
    const label = chars.join("") + (clipped ? "…" : "");
    ctx.fillText(label, x, y);
    lines.push(label);
  }
  function line(x: number, y: number, end: number) {
    ctx.strokeStyle = "#e1dbea";
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(end, y);
    ctx.stroke();
  }
  const n = (v: number) => v.toLocaleString(locale, { maximumFractionDigits: 1 });
  const time = duration(s.total, locale);
  text("Strigis Reader", 64, 88, 43, white, 450, 700, "left", true);
  text(period, 1016, 87, 32, lavender, 510, 600, "right");
  if (book) {
    const x = 64,
      y = 151,
      w = 271,
      h = 384;
    if (cover) {
      const k = Math.min(w / cover.naturalWidth, h / cover.naturalHeight);
      const cw = cover.naturalWidth * k,
        ch = cover.naturalHeight * k;
      ctx.save();
      ctx.shadowColor = "#100a2588";
      ctx.shadowBlur = 22;
      ctx.shadowOffsetY = 11;
      ctx.drawImage(cover, x + (w - cw) / 2, y + (h - ch) / 2, cw, ch);
      ctx.restore();
    } else {
      ctx.fillStyle = lavender;
      ctx.fillRect(x, y, w, h);
      ctx.fillStyle = accent;
      ctx.fillRect(x + 14, y, 6, h);
      text("S", x + w / 2, y + 224, 121, purple, w, 700, "center", true);
    }
    const meta = [
      book.series && [book.series, book.number].filter(Boolean).join(" "),
      formats(book),
      book.language,
    ].filter(Boolean);
    text(meta.join("  ·  "), 382, 187, 30, lavender, 634, 600);
    const title = book.title.trim();
    ctx.font = "700 51px Georgia, serif";
    const split = Array.from(title.slice(0, 200));
    while (split.length && ctx.measureText(split.join("")).width > 630) split.pop();
    let first = split.join("");
    if (first.length < title.length && first.lastIndexOf(" ") > 6)
      first = first.slice(0, first.lastIndexOf(" "));
    text(first, 382, 267, 51, white, 634, 700, "left", true);
    if (first.length < title.length)
      text(title.slice(first.length), 382, 328, 51, white, 634, 700, "left", true);
    text(book.author || "", 382, 389, 35, lavender, 634);
    const progress =
      book.progress == null
        ? ""
        : book.progress.toLocaleString(locale, { style: "percent", maximumFractionDigits: 1 });
    text(
      [book.status && t(`journal.${book.status}`), progress].filter(Boolean).join("  ·  "),
      382,
      481,
      34,
      white,
      634,
      650,
    );
    if (progress) {
      ctx.fillStyle = "#ffffff33";
      ctx.fillRect(382, 511, 634, 12);
      ctx.fillStyle = "#e9ce81";
      ctx.fillRect(382, 511, 634 * Math.max(0, Math.min(1, book.progress ?? 0)), 12);
    }
  } else {
    text(scope || t("card.global"), 64, 207, 54, lavender, 952, 700, "left", true);
    text(time, 60, 359, 101, white, 958, 750);
    text(t("journal.total"), 65, 420, 36, lavender, 950);
    text(`${t("journal.completed")}  ·  ${n(s.completed)}`, 64, 532, 38, "#ffe2a1", 950, 650);
  }
  const metrics = [
    book ? [time, "total"] : [n(s.activeBooks), "activeBooks"],
    [n(s.activeDays), "activeDays"],
    [n(s.sessions), "sessions"],
    s.wpm != null
      ? [n(s.wpm), "wpm"]
      : s.pagesPerHour != null
        ? [n(s.pagesPerHour), "pagesPerHour"]
        : [duration(s.dailyAverage, locale), "dailyAverage"],
  ] as const;
  metrics.forEach(([value, key], i) => {
    const x = i % 2 ? 562 : 64,
      y = i < 2 ? 707 : 884;
    text(value, x, y, 53, ink, 452, 720);
    text(t(`journal.${key}`), x, y + 52, 30, muted, 452);
  });
  line(64, 797, 1016);
  line(64, 986, 1016);
  text(t("card.weekdays"), 64, 1057, 36, ink, 952, 650);
  const values = weekdays(s.days);
  const peak = Math.max(1, ...values);
  values.forEach((v, i) => {
    const x = 132 + 136 * i;
    const h = v ? Math.max(6, (132 * v) / peak) : 3;
    ctx.fillStyle = v === peak ? purple : v ? accent : "#e0dbea";
    if (design === "sunset") {
      ctx.beginPath();
      ctx.roundRect(x - 30, 1234 - h, 60, h, 30);
      ctx.fill();
    } else ctx.fillRect(x - 40, 1234 - h, 80, h);
    text(
      new Date(2024, 0, 1 + i).toLocaleDateString(locale, { weekday: "short" }),
      x,
      1290,
      29,
      muted,
      130,
      600,
      "center",
    );
  });
  const image = canvas.toDataURL("image/jpeg", 0.93);
  canvas.width = canvas.height = 0;
  if (!image.startsWith("data:image/jpeg;base64,")) throw Error("jpeg");
  return { image, alt: lines.join(" · ") };
}
