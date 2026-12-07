import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { toast } from "vue-sonner";
import { i18n } from "@/locales";
import { api, EVENTS, inTauri } from "@/services/ipc";
import type { ActiveDownloadProgress, AppInfo, DashboardStats, DownloadProgressEvent, DownloadResult, DownloadSummary, EngineId, EngineInstallProgress, EngineStatus } from "@/types";

/** Obrigatórios para baixar. O Deno é exigido pelo yt-dlp para o YouTube. */
const REQUIRED_ENGINES: EngineId[] = ["yt-dlp", "ffmpeg", "ffprobe", "deno"];

export const useAppStore = defineStore("app", () => {
  const info = ref<AppInfo | null>(null);
  const engines = ref<EngineStatus[]>([]);
  const enginesLoading = ref(true);
  const stats = ref<DashboardStats | null>(null);
  const recent = ref<DownloadSummary[] | null>(null);
  const downloadsRevision = ref(0);
  const downloadProgress = ref<Partial<Record<string, ActiveDownloadProgress>>>({});
  let dashboardRequest = 0;

  /** Instalações em andamento, com o último progresso recebido. */
  const installing = ref<Partial<Record<EngineId, EngineInstallProgress | null>>>({});

  const missingEngines = computed(() =>
    REQUIRED_ENGINES.filter((id) => !engines.value.find((e) => e.engine === id)?.available),
  );
  const enginesReady = computed(() => engines.value.length > 0 && missingEngines.value.length === 0);
  const isInstalling = computed(() => Object.keys(installing.value).length > 0);

  if (inTauri) {
    void import("@tauri-apps/api/event").then(({ listen }) =>
      Promise.all([
        listen<EngineInstallProgress>(EVENTS.engineInstallProgress, ({ payload }) => {
          if (payload.engine in installing.value) installing.value[payload.engine] = payload;
        }),
        listen<DownloadProgressEvent>(EVENTS.downloadProgress, ({ payload }) => {
          if (payload.stage === "finished") {
            delete downloadProgress.value[payload.id];
          } else {
            downloadProgress.value[payload.id] = payload;
          }
        }),
        listen<DownloadResult>(EVENTS.downloadResult, ({ payload }) => {
          const { t } = i18n.global;
          if (payload.error === "download_cancelled") return;
          const message = payload.name
            ? t("newDownload.saved", { name: payload.name })
            : t(`newDownload.errors.${payload.error}`, t("newDownload.errors.download_failed"));
          if (payload.name) toast.success(message);
          else toast.error(message);
          void api.notifyDownload(!!payload.name, "Kliqo Downloader", message).catch(() => {});
        }),
        listen(EVENTS.downloadsChanged, () => {
          downloadsRevision.value++;
          void loadDashboard().catch(() => {});
        }),
      ]),
    );
  }

  async function loadInfo() {
    if (inTauri) info.value = await api.getAppInfo();
  }

  async function checkEngines() {
    enginesLoading.value = true;
    try {
      if (inTauri) engines.value = await api.getEngineStatus();
    } finally {
      enginesLoading.value = false;
    }
  }

  async function installEngine(id: EngineId) {
    if (id in installing.value) return;
    installing.value[id] = null;
    try {
      engines.value = await api.installEngine(id);
    } finally {
      delete installing.value[id];
    }
  }

  /** Instala, em sequência, os motores ausentes que o app sabe instalar. */
  async function installMissing(onEach?: (id: EngineId, error?: unknown) => void) {
    for (const id of REQUIRED_ENGINES) {
      // Reavalia a cada passo: um pacote pode trazer mais de um motor (ex.: FFmpeg + FFprobe).
      const st = engines.value.find((e) => e.engine === id);
      if (!st || st.available || !st.installable) continue;
      try {
        await installEngine(id);
        onEach?.(id);
      } catch (e) {
        onEach?.(id, e);
      }
    }
  }

  async function loadDashboard() {
    if (!inTauri) {
      stats.value = { completed: 0, inProgress: 0, failed: 0, totalBytes: 0 };
      recent.value = [];
      return;
    }
    const request = ++dashboardRequest;
    const [s, r] = await Promise.all([api.getDashboardStats(), api.listRecentDownloads(50)]);
    if (request !== dashboardRequest) return;
    stats.value = s;
    recent.value = r;
  }

  return {
    info,
    engines,
    enginesLoading,
    enginesReady,
    missingEngines,
    installing,
    isInstalling,
    stats,
    recent,
    downloadsRevision,
    downloadProgress,
    loadInfo,
    checkEngines,
    installEngine,
    installMissing,
    loadDashboard,
  };
});
