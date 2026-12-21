import type { Mark, Session, Work } from "./data";
import type { Summary } from "./statistics";
export type Dataset = "statistics" | "history" | "marks";
export type Extension = "json" | "csv" | "md";
function cell(value: unknown) {
  const string =
    typeof value === "object" && value !== null ? JSON.stringify(value) : String(value ?? "");
  const prefix = typeof value === "string" && /^(?:\s*[=+@-]|[\t\n\r])/u.test(string) ? "'" : "";
  return `"${prefix}${string.replaceAll('"', '""')}"`;
}
function csv(rows: object[]) {
  const keys = [...new Set(rows.flatMap((row) => Object.keys(row)))];
  return `${[keys, ...rows.map((row) => keys.map((k) => Reflect.get(row, k)))]
    .map((row) => row.map(cell).join(","))
    .join("\r\n")}\r\n`;
}
function literal(text: string) {
  return text
    .replace(/\r\n?/gu, "\n")
    .split("\n")
    .map((line) => `    ${line}`)
    .join("\n");
}
export function serialize(
  dataset: Dataset,
  extension: Extension,
  books: Work[],
  sessions: Session[],
  marks: Mark[],
  summary: Summary,
  goal: number,
) {
  const titles = new Map(books.map((b) => [b.id, b.title]));
  const title = (id: string) => titles.get(id) ?? id;
  if (extension === "md") {
    if (dataset !== "marks") throw Error("format");
    return marks
      .map((m) =>
        [
          `## ${m.kind}`,
          "",
          literal(
            [title(m.book), m.title, m.quote, m.body, JSON.stringify(m.anchor)]
              .filter(Boolean)
              .join("\n\n"),
          ),
        ].join("\n"),
      )
      .join("\n\n");
  }
  const { days, ...metrics } = summary;
  const stats = { ...metrics, goal, timeZone: Intl.DateTimeFormat().resolvedOptions().timeZone };
  const rows =
    dataset === "history"
      ? sessions.map((s) => ({ title: title(s.book), ...s }))
      : dataset === "marks"
        ? marks.map((m) => ({ bookTitle: title(m.book), ...m }))
        : [{ ...stats, days }];
  if (extension === "csv") {
    if (dataset !== "statistics") return csv(rows);
    return csv([
      ...Object.entries(stats).map(([metric, value]) => ({ metric, value })),
      ...Object.entries(days).map(([metric, value]) => ({ metric, value })),
    ]);
  }
  return JSON.stringify({ version: 1, dataset, rows }, null, 2);
}
