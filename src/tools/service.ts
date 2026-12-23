import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "vue-i18n";
export function service<T>(
  command: "opds" | "backup" | "storage_info",
  op: string,
  data: object = {},
) {
  return invoke<T>(command, { request: { op, ...data } });
}
export function useLabels() {
  const { t, te, locale } = useI18n();
  function failureKey(reason: unknown) {
    const key = reason instanceof Error ? reason.message : String(reason);
    for (const prefix of ["tools.errors", "cloud.result", "shelf.errors"]) {
      const path = `${prefix}.${key}`;
      if (/^[a-zA-Z]+$/.test(key) && te(path)) return path;
    }
    return "tools.errors.failed";
  }
  function failure(reason: unknown) {
    return t(failureKey(reason));
  }
  function bytes(n: number) {
    const units = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"];
    const i = Math.max(0, Math.min(units.length - 1, Math.floor(Math.log10(Math.max(1, n)) / 3)));
    return (n / 1000 ** i).toLocaleString(locale.value, {
      style: "unit",
      unit: units[i],
      maximumFractionDigits: 1,
    });
  }
  function date(stamp: number) {
    return new Date(stamp).toLocaleString(locale.value, {
      dateStyle: "medium",
      timeStyle: "short",
    });
  }
  return { t, locale, failure, failureKey, bytes, date };
}
