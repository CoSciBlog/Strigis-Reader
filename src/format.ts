export function dateLabel(date: Date, locale: string) {
  return new Intl.DateTimeFormat(locale, {
    weekday: "short",
    year: "numeric",
    month: "short",
    day: "numeric",
  }).format(date);
}
export function durationParts(seconds: number, locale: string) {
  const whole = Math.floor(Math.max(0, seconds));
  const formatted = new Intl.NumberFormat(locale);
  const minutes = Math.floor(whole / 60);
  return [
    { key: "minute", value: minutes },
    { key: "second", value: whole % 60 },
  ]
    .filter((unit) => unit.value > 0 || (whole === 0 && unit.key === "second"))
    .map((unit) => ({ ...unit, count: formatted.format(unit.value) }));
}
export function megabyteLabel(bytes: number, locale: string) {
  const mb = bytes / 1_000_000;
  const small = mb > 0 && mb < 0.01;
  const size = (small ? 0.01 : mb).toLocaleString(locale, {
    style: "unit",
    unit: "megabyte",
    maximumFractionDigits: 2,
  });
  return small ? `< ${size}` : size;
}
