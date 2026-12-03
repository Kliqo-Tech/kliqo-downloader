/** Detecção simples da plataforma para ajustes de layout (ex.: semáforos do macOS). */
const ua = navigator.userAgent;

export const platform = {
  isMac: /Mac OS X|Macintosh/.test(ua),
  isWindows: /Windows/.test(ua),
  isLinux: /Linux/.test(ua) && !/Android/.test(ua),
};

export const modKey = platform.isMac ? "⌘" : "Ctrl";
