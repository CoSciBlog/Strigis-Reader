export function duration(ms: number, locale: string) {
  const seconds = Math.floor(ms / 1000);
  const items = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60];
  return items
    .map((n, i) =>
      n || (!seconds && i === 2)
        ? new Intl.NumberFormat(locale, {
            style: "unit",
            unit: ["hour", "minute", "second"][i],
            unitDisplay: "short",
          }).format(n)
        : "",
    )
    .filter(Boolean)
    .join(" ");
}
