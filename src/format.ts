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
