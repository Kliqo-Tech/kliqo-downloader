// Tipos espelhados das estruturas Rust (src-tauri/src/models, domain).

export type DownloadStatus =
  | "queued"
  | "fetching_metadata"
  | "downloading"
  | "processing"
  | "converting"
  | "completed"
  | "paused"
  | "cancelled"
  | "failed";

export type MediaFormat = "mp4" | "mp3" | "m4a" | "wav" | "flac" | "opus" | "aac";
export type EngineId = "yt-dlp" | "ffmpeg" | "ffprobe" | "deno";

export interface AppInfo {
  name: string;
  version: string;
  identifier: string;
  os: string;
  arch: string;
  dataDir: string;
}

export interface EngineStatus {
  engine: EngineId;
  available: boolean;
  version: string | null;
  path: string | null;
  source: "managed" | "bundled" | "system" | null;
  installable: boolean;
}

export interface EngineInstallProgress {
  engine: EngineId;
  stage: "downloading" | "verifying" | "extracting";
  downloaded: number;
  total: number | null;
}

export interface DashboardStats {
  completed: number;
  inProgress: number;
  failed: number;
  totalBytes: number;
}

export type ActiveDownloadProgress =
  | { stage: "downloading"; percent: number }
  | { stage: "processing" };

export type DownloadProgressEvent = { id: string } & (ActiveDownloadProgress | { stage: "finished" });

export interface DownloadSummary {
  id: string;
  title: string;
  format: MediaFormat;
  quality: string;
  status: DownloadStatus;
  outputPath: string | null;
  fileSize: number | null;
  createdAt: string;
  completedAt: string | null;
}

export interface Playlist {
  title: string;
  items: { title: string; url: string }[];
  limited: boolean;
}

export interface DownloadResult {
  name: string | null;
  error: AppErrorPayload["code"] | null;
}

export interface MediaMetadata {
  title: string;
  duration: number | null;
}

export interface ValidatedUrl {
  url: string;
  host: string;
  kind: "video" | "playlist";
}

export type ThemePreference = "system" | "light" | "dark";
export type LanguagePreference = "auto" | "pt-BR" | "en" | "es";

export interface AppSettings {
  theme: ThemePreference;
  language: LanguagePreference;
  downloadDir: string;
  downloadDestination: "default" | "ask";
  defaultFormat: MediaFormat;
  defaultVideoQuality: string;
  defaultAudioQuality: string;
  maxConcurrentDownloads: string;
  notifyOnComplete: string;
  notifyOnFailure: string;
  clipboardWatch: string;
  keepHistory: string;
}

export interface AppErrorPayload {
  code: "download_cancelled" | "download_duplicate" | "metadata_unavailable" | "download_failed" | "download_limit" | "download_destination" | "download_engines" | "download_playlist" | "database" | "io" | "network" | "validation" | "not_found" | "internal" | "unavailable";
  message: string;
}
