const UNITS = ["B", "KB", "MB", "GB", "TB"];

/** Formata bytes em unidade legível (base 1024), respeitando o locale. */
export function formatBytes(bytes: number, locale = "pt-BR"): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return `0 B`;
  const exp = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), UNITS.length - 1);
  const value = bytes / 1024 ** exp;
  const digits = exp === 0 || value >= 100 ? 0 : 1;
  return `${value.toLocaleString(locale, { maximumFractionDigits: digits, minimumFractionDigits: digits })} ${UNITS[exp]}`;
}

/** Formata segundos como mm:ss ou h:mm:ss. */
export function formatDuration(totalSeconds: number): string {
  const s = Math.max(0, Math.round(totalSeconds));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(sec)}` : `${pad(m)}:${pad(sec)}`;
}
