<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Film, FolderOpen, Music, Play, Trash2, X } from "lucide-vue-next";
import { Badge, type BadgeVariants } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { api, IpcError } from "@/services/ipc";
import { Progress } from "@/components/ui/progress";
import { formatBytes } from "@/utils";
import type { ActiveDownloadProgress, DownloadSummary } from "@/types";

const props = defineProps<{ item: DownloadSummary; progress?: ActiveDownloadProgress }>();
const { t, locale } = useI18n();

const isAudio = computed(() => props.item.format !== "mp4");
const qualityLabel = computed(() => {
  const q = props.item.quality;
  if (isAudio.value) return q === "vbr" ? "VBR" : `${q} kbps`;
  return q === "best" ? "Auto" : `${q}p`;
});
const meta = computed(() =>
  [qualityLabel.value, props.item.fileSize ? formatBytes(props.item.fileSize, locale.value) : null]
    .filter(Boolean)
    .join(" • "),
);
const badge = computed<BadgeVariants["variant"]>(() => {
  switch (props.item.status) {
    case "completed":
      return "success";
    case "failed":
      return "destructive";
    case "paused":
    case "cancelled":
      return "secondary";
    default:
      return "default";
  }
});
const progress = computed(() => props.item.status === "downloading" ? props.progress : undefined);
const percent = computed(() => progress.value?.stage === "downloading" ? progress.value.percent : null);
const status = computed(() => progress.value?.stage === "processing" ? "processing" : props.item.status);
const busy = ref(false);

async function openOutput(reveal: boolean) {
  if (busy.value) return;
  busy.value = true;
  try {
    await api.openDownload(props.item.id, reveal);
  } catch (error) {
    const missing = error instanceof IpcError && error.code === "not_found";
    toast.error(t(missing ? "downloads.fileMissing" : "downloads.openError"));
  } finally {
    busy.value = false;
  }
}

async function cancelDownload() {
  if (busy.value) return;
  busy.value = true;
  try {
    await api.cancelDownload(props.item.id);
  } catch {
    toast.error(t("downloads.cancelError"));
  } finally {
    busy.value = false;
  }
}

async function deleteOutput() {
  const { id, outputPath } = props.item;
  if (busy.value || !outputPath) return;
  busy.value = true;
  try {
    const { confirm } = await import("@tauri-apps/plugin-dialog");
    const confirmed = await confirm(t("downloads.deleteConfirmation", { path: outputPath }), {
      title: t("downloads.deleteFile"),
      kind: "warning",
      okLabel: t("downloads.deleteFile"),
      cancelLabel: t("downloads.cancelDelete"),
    });
    if (!confirmed) return;
    await api.deleteDownloadFile(id);
    toast.success(t("downloads.fileDeleted"));
  } catch {
    toast.error(t("downloads.deleteError"));
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <div class="flex items-center gap-4 py-3">
    <div class="grid size-14 shrink-0 place-content-center rounded-lg bg-secondary text-accent-foreground">
      <Music v-if="isAudio" class="size-6" />
      <Film v-else class="size-6" />
    </div>
    <div class="min-w-0 flex-1 space-y-1">
      <p class="truncate text-[15px] font-medium" :title="item.title">{{ item.title }}.{{ item.format }}</p>
      <p class="text-sm text-muted-foreground">{{ meta }}</p>
      <Progress v-if="percent !== null" :model-value="percent" :aria-label="t('status.downloading')" class="mt-2" />
    </div>
    <span v-if="percent !== null" class="text-sm text-muted-foreground tabular-nums">{{ (percent / 100).toLocaleString(locale, { style: "percent" }) }}</span>
    <div class="flex shrink-0 flex-wrap items-center justify-end gap-1">
      <Badge v-if="percent === null" :variant="badge">{{ t(`status.${status}`) }}</Badge>
      <Button
        v-if="['queued', 'downloading'].includes(item.status)" type="button" variant="ghost" size="icon-sm"
        :disabled="busy" :aria-label="t('downloads.cancelDownload')" :title="t('downloads.cancelDownload')"
        @click="cancelDownload"
      >
        <X aria-hidden="true" />
      </Button>
      <template v-if="item.status === 'completed' && item.outputPath">
        <Button
          type="button" variant="ghost" size="icon-sm" :disabled="busy"
          :aria-label="t('downloads.openFile')" :title="t('downloads.openFile')"
          @click="openOutput(false)"
        >
          <Play aria-hidden="true" />
        </Button>
        <Button
          type="button" variant="ghost" size="icon-sm" :disabled="busy"
          :aria-label="t('downloads.revealFile')" :title="t('downloads.revealFile')"
          @click="openOutput(true)"
        >
          <FolderOpen aria-hidden="true" />
        </Button>
        <Button
          type="button" variant="ghost" size="icon-sm" class="text-destructive" :disabled="busy"
          :aria-label="t('downloads.deleteFile')" :title="t('downloads.deleteFile')"
          @click="deleteOutput"
        >
          <Trash2 aria-hidden="true" />
        </Button>
      </template>
    </div>
  </div>
</template>
