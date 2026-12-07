import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { api, inTauri } from "@/services/ipc";
import { useAppStore } from "@/stores/app";
import type { DownloadSummary } from "@/types";

export function useDownloadList(history = false) {
  const app = useAppStore();
  const { t } = useI18n();
  const search = ref("");
  const downloads = ref<DownloadSummary[] | null>(inTauri ? null : []);

  const normalize = (value: string) => value.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const query = computed(() => normalize(search.value.trim()));
  const status = ref("");
  const items = computed(() => downloads.value?.filter((item) => {
    if (status.value && item.status !== status.value) return false;
    const filename = item.outputPath?.split(/[/\\]/).at(-1);
    return normalize(filename ?? `${item.title}.${item.format}`).includes(query.value)
      || normalize(item.title).includes(query.value);
  }));

  watch(() => app.downloadsRevision, async (_, __, onCleanup) => {
    if (!inTauri) return;
    let valid = true;
    onCleanup(() => { valid = false; });
    try {
      const result = await api.listDownloads(history);
      if (valid) downloads.value = result;
    } catch {
      if (valid) toast.error(t("common.error"));
    }
  }, { immediate: true });
  return { app, search, query, status, items };
}
