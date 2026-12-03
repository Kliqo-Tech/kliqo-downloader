import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { IpcError } from "@/services/ipc";
import { useAppStore } from "@/stores/app";
import { formatBytes } from "@/utils";
import type { EngineId, EngineInstallProgress } from "@/types";

/** Ações de instalação de motores com feedback por toast. */
export function useEngineInstall() {
  const { t, locale } = useI18n();
  const app = useAppStore();

  const describe = (err: unknown) => (err instanceof IpcError ? err.message : String(err));

  async function install(id: EngineId) {
    try {
      await app.installEngine(id);
      toast.success(t("engines.installed", { engine: id }));
    } catch (e) {
      toast.error(t("engines.installFailed", { engine: id }), { description: describe(e) });
    }
  }

  async function installMissing() {
    await app.installMissing((id, err) => {
      if (err) toast.error(t("engines.installFailed", { engine: id }), { description: describe(err) });
      else toast.success(t("engines.installed", { engine: id }));
    });
  }

  /** Texto e percentual do progresso atual (percentual nulo = indeterminado). */
  function progressOf(p: EngineInstallProgress | null | undefined): { label: string; percent: number | null } {
    if (!p) return { label: t("engines.stage.downloading", { pct: "" }).trim(), percent: null };
    if (p.stage !== "downloading") return { label: t(`engines.stage.${p.stage}`), percent: 100 };
    const percent = p.total ? Math.min(100, (p.downloaded / p.total) * 100) : null;
    const pct =
      percent !== null
        ? `${Math.floor(percent)}%`
        : formatBytes(p.downloaded, locale.value);
    return { label: t("engines.stage.downloading", { pct }), percent };
  }

  return { install, installMissing, progressOf };
}
