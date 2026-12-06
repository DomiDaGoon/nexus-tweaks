import { t } from "../lib/i18n";
export const NA = t("not available");

export function bytes(n: number | null | undefined, digits = 1): string {
  if (n == null || !Number.isFinite(n)) return NA;
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let v = n;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(i === 0 ? 0 : digits)} ${units[i]}`;
}

export function rate(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n)) return NA;
  // Network usually in bit/s.
  const bits = n * 8;
  if (bits >= 1e9) return `${(bits / 1e9).toFixed(2)} Gbit/s`;
  if (bits >= 1e6) return `${(bits / 1e6).toFixed(1)} Mbit/s`;
  if (bits >= 1e3) return `${(bits / 1e3).toFixed(0)} kbit/s`;
  return `${bits.toFixed(0)} bit/s`;
}

export function pct(n: number | null | undefined, digits = 0): string {
  if (n == null || !Number.isFinite(n)) return NA;
  return `${n.toFixed(digits)} %`;
}

export function mhz(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n) || n <= 0) return NA;
  return n >= 1000 ? `${(n / 1000).toFixed(2)} GHz` : `${n} MHz`;
}

export function duration(secs: number): string {
  const d = Math.floor(secs / 86400);
  const h = Math.floor((secs % 86400) / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return [d && `${d} ${t("d")}`, h && `${h} ${t("h")}`, `${m} ${t("min")}`].filter(Boolean).join(" ");
}

export const orNA = (s: string | null | undefined): string => (s && s.trim() ? s : NA);
