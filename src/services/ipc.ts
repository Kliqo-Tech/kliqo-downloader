import { invoke, isTauri } from "@tauri-apps/api/core";
import type { AppErrorPayload, AppInfo, AppSettings, DashboardStats, DownloadSummary, EngineId, EngineStatus, MediaMetadata, Playlist, ValidatedUrl } from "@/types";

/** Erro tipado vindo do backend Rust. */
export class IpcError extends Error {
  constructor(public readonly code: AppErrorPayload["code"], message: string) {
    super(message);
    this.name = "IpcError";
  }
}

export const inTauri = isTauri();

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!inTauri) {
    // Fora do Tauri (ex.: `npm run dev` no navegador) não há backend.
    throw new IpcError("unavailable", "Backend nativo indisponível fora do aplicativo.");
  }
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    const e = err as Partial<AppErrorPayload>;
    throw new IpcError(e?.code ?? "internal", e?.message ?? String(err));
  }
}

/** Ponto único de acesso aos comandos do backend. */
export const api = {
  readClipboardLink: () => call<string | null>("read_clipboard_link"),
  notifyDownload: (success: boolean, title: string, message: string) =>
    call<void>("notify_download", { success, title, message }),
  getAppInfo: () => call<AppInfo>("get_app_info"),
  getEngineStatus: () => call<EngineStatus[]>("get_engine_status"),
  getDashboardStats: () => call<DashboardStats>("get_dashboard_stats"),
  listRecentDownloads: (limit = 5) => call<DownloadSummary[]>("list_recent_downloads", { limit }),
  installEngine: (engine: EngineId) => call<EngineStatus[]>("install_engine", { engine }),
  validateUrl: (input: string) => call<ValidatedUrl>("validate_url", { input }),
  getMediaMetadata: (input: string) => call<MediaMetadata>("get_media_metadata", { input }),
  inspectPlaylist: (input: string) => call<Playlist>("inspect_playlist", { input }),
  enqueuePlaylist: (playlist: {
    title: string; items: Playlist["items"]; format: "mp4" | "mp3"; quality: string; destination?: string;
  }) => call<number>("enqueue_playlist", { playlist }),
  cancelDownload: (id: string) => call<void>("cancel_download", { id }),
  listDownloads: (history = false) => call<DownloadSummary[]>("list_downloads", { history }),
  deleteDownloadFile: (id: string) => call<void>("delete_download_file", { id }),
  openDownload: (id: string, reveal: boolean) => call<void>("open_download", { id, reveal }),
  startDownload: (request: { url: string; format: "mp4" | "mp3"; quality: string; destination?: string }) =>
    call<string>("start_download", { request }),
  getSettings: () => call<AppSettings>("get_settings"),
  setSetting: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) =>
    call<void>("set_setting", { key, value: String(value) }),
};

export const EVENTS = {
  downloadProgress: "download-progress",
  downloadResult: "download-result",
  downloadsChanged: "downloads-changed",
  engineInstallProgress: "engine-install-progress",
} as const;
