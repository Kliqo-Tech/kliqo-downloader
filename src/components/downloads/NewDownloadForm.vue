<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { refDebounced, useIntervalFn } from "@vueuse/core";
import { AlertTriangle, Download, Link2, ListVideo, LoaderCircle, PlayCircle, Search } from "lucide-vue-next";
import { useEngineInstall } from "@/composables/useEngineInstall";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, type SelectOption } from "@/components/ui/select";
import { api, inTauri, IpcError } from "@/services/ipc";
import { useSettingsStore } from "@/stores/settings";
import { useAppStore } from "@/stores/app";
import { formatDuration } from "@/utils";
import type { MediaMetadata, ValidatedUrl } from "@/types";

const submitting = ref(false);
const validatedInput = ref("");

const { t } = useI18n();
const settingsStore = useSettingsStore();
const app = useAppStore();

const { installMissing } = useEngineInstall();
const installableMissing = computed(() =>
  app.engines.some((e) => !e.available && e.installable && app.missingEngines.includes(e.engine)),
);

const url = ref("");
const debouncedUrl = refDebounced(url, 250);
const validated = ref<ValidatedUrl | null>(null);
const urlError = ref<string | null>(null);
const preview = ref<MediaMetadata | null>(null);
const previewError = ref<"unavailable" | "playlist" | null>(null);
const previewing = ref(false);
let urlRevision = 0;

watch(url, () => {
  urlRevision++;
  preview.value = null;
  previewError.value = null;
}, { flush: "sync" });

let lastClipboardLink: string | null = null;
let readingClipboard = false;
useIntervalFn(async () => {
  if (!inTauri || !settingsStore.loaded || settingsStore.settings.clipboardWatch !== "true"
    || !document.hasFocus() || url.value || submitting.value || readingClipboard) return;
  readingClipboard = true;
  try {
    const link = await api.readClipboardLink();
    if (link && link !== lastClipboardLink && !url.value && settingsStore.settings.clipboardWatch === "true") {
      url.value = link;
      lastClipboardLink = link;
    }
  } catch {
    // Clipboard access may be unavailable while another app holds the clipboard.
  } finally {
    readingClipboard = false;
  }
}, 1200);

const format = ref<"mp4" | "mp3">(settingsStore.settings.defaultFormat === "mp3" ? "mp3" : "mp4");
const quality = ref(format.value === "mp4" ? settingsStore.settings.defaultVideoQuality : settingsStore.settings.defaultAudioQuality);

const formatOptions = computed<SelectOption[]>(() => [
  { value: "mp4", label: t("newDownload.formats.mp4") },
  { value: "mp3", label: t("newDownload.formats.mp3") },
]);

const qualityOptions = computed<SelectOption[]>(() =>
  format.value === "mp4"
    ? ["best", "2160", "1440", "1080", "720", "480", "360", "240"].map((v) => ({ value: v, label: t(`quality.${v}`) }))
    : ["320", "256", "192", "128", "96", "64", "vbr"].map((v) => ({
        value: v,
        label: v === "vbr" ? t("quality.vbr") : t("quality.kbps", { n: v }),
      })),
);

watch(format, (f) => {
  quality.value = f === "mp4" ? settingsStore.settings.defaultVideoQuality : settingsStore.settings.defaultAudioQuality;
});

/** Validação local usada fora do app (pré-visualização no navegador). */
function validateLocally(input: string): ValidatedUrl {
  const u = new URL(input.trim());
  if (!/^https?:$/.test(u.protocol)) throw new Error(t("common.error"));
  const isPlaylist = u.pathname.startsWith("/playlist") || (u.searchParams.has("list") && !u.pathname.startsWith("/watch"));
  return { url: u.toString(), host: u.hostname, kind: isPlaylist ? "playlist" : "video" };
}

watch(debouncedUrl, async (value) => {
  validated.value = null;
  urlError.value = null;
  if (!value.trim()) return;
  try {
    const result = inTauri ? await api.validateUrl(value) : validateLocally(value);
    if (value !== url.value) return;
    validatedInput.value = value;
    validated.value = result;
  } catch (e) {
    if (value !== url.value) return;
    urlError.value = e instanceof IpcError ? e.message : t("common.error");
  }
});

const canPreview = computed(() =>
  inTauri && validated.value?.kind === "video" && validatedInput.value === url.value &&
  ["yt-dlp", "deno"].every((id) => app.engines.some((engine) => engine.engine === id && engine.available)),
);

async function inspect() {
  if (!validated.value || !canPreview.value || previewing.value) return;
  const revision = urlRevision;
  previewing.value = true;
  previewError.value = null;
  try {
    const result = await api.getMediaMetadata(validated.value.url);
    if (revision === urlRevision) preview.value = result;
  } catch (error) {
    if (revision === urlRevision) {
      previewError.value = error instanceof IpcError && error.code === "download_playlist"
        ? "playlist"
        : "unavailable";
    }
  } finally {
    previewing.value = false;
  }
}

const canSubmit = computed(() =>
  inTauri && settingsStore.loaded && app.enginesReady && !submitting.value &&
  validated.value?.kind === "video" && validatedInput.value === url.value && previewError.value !== "playlist",
);

async function submit() {
  if (!validated.value || !canSubmit.value) return;
  const request = { url: validated.value.url, format: format.value, quality: quality.value };
  const input = url.value;
  submitting.value = true;
  try {
    let destination: string | undefined;
    if (settingsStore.settings.downloadDestination === "ask") {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const folder = await open({
        title: t("newDownload.chooseDestination"),
        directory: true,
        multiple: false,
        defaultPath: settingsStore.settings.downloadDir || undefined,
      });
      if (typeof folder !== "string") return;
      destination = folder;
    }
    await api.startDownload({ ...request, destination });
    if (url.value === input) url.value = "";
    toast.success(t("newDownload.queued"));
  } catch (error) {
    const code = error instanceof IpcError ? error.code : "internal";
    const key = `newDownload.errors.${code}`;
    toast.error(t("common.error"), { description: t(key, t("newDownload.errors.download_failed")) });
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <form class="space-y-5" @submit.prevent="submit">
    <div class="space-y-2">
      <div class="relative">
        <Link2 class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          v-model="url"
          type="url"
          inputmode="url"
          autocomplete="off"
          spellcheck="false"
          class="pl-10"
          :placeholder="t('newDownload.placeholder')"
          :aria-label="t('newDownload.placeholder')"
          :invalid="!!urlError"
          aria-describedby="url-hint"
        />
      </div>
      <p id="url-hint" class="min-h-5 text-xs" aria-live="polite">
        <span v-if="urlError" class="text-destructive">{{ urlError }}</span>
        <span v-else-if="validated?.kind === 'playlist'" class="inline-flex items-center gap-1.5 text-accent-foreground">
          <ListVideo class="size-3.5" />{{ t("newDownload.playlistDetected") }}
        </span>
        <span v-else-if="validated" class="inline-flex items-center gap-1.5 text-muted-foreground">
          <PlayCircle class="size-3.5" />{{ t("newDownload.videoDetected", { host: validated.host }) }}
        </span>
      </p>
    </div>

    <div v-if="canPreview" class="space-y-2">
      <Button v-if="!preview" type="button" size="sm" variant="outline" :disabled="previewing" @click="inspect">
        <LoaderCircle v-if="previewing" class="animate-spin" />
        <Search v-else />
        {{ t(previewing ? "newDownload.inspecting" : "newDownload.inspect") }}
      </Button>
      <div aria-live="polite">
        <div v-if="preview" class="space-y-1 rounded-lg border border-border px-3.5 py-2.5">
          <p class="break-words text-sm font-medium">{{ preview.title }}</p>
          <p v-if="preview.duration !== null" class="text-xs text-muted-foreground">
            {{ t("newDownload.duration", { time: formatDuration(preview.duration) }) }}
          </p>
        </div>
        <p v-else-if="previewError" class="text-xs text-destructive">
          {{ t(previewError === "playlist" ? "newDownload.playlistDetected" : "newDownload.previewUnavailable") }}
        </p>
      </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-2">
      <div class="space-y-2">
        <Label for="nd-format">{{ t("newDownload.format") }}</Label>
        <Select id="nd-format" v-model="format" :options="formatOptions" />
      </div>
      <div class="space-y-2">
        <Label for="nd-quality">{{ t("newDownload.quality") }}</Label>
        <Select id="nd-quality" v-model="quality" :options="qualityOptions" />
      </div>
    </div>

    <div class="space-y-3">
      <Button type="submit" size="lg" class="w-full" :disabled="!canSubmit">
        <LoaderCircle v-if="submitting" class="animate-spin" />
        <Download v-else />
        {{ t(submitting ? "status.downloading" : "newDownload.start") }}
      </Button>
      <div
        v-if="inTauri && !app.enginesLoading && !app.enginesReady"
        class="flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg bg-warning/10 px-3.5 py-2.5 text-xs"
      >
        <p class="flex flex-1 items-start gap-2 text-muted-foreground">
          <AlertTriangle class="mt-px size-3.5 shrink-0 text-warning" />
          {{ t("engines.requiredMissing", { list: app.missingEngines.join(", ") }) }}
        </p>
        <Button
          v-if="installableMissing"
          type="button"
          variant="secondary"
          size="sm"
          :disabled="app.isInstalling"
          @click="installMissing"
        >
          <Download />{{ app.isInstalling ? t("engines.stage.extracting") : t("engines.installMissing") }}
        </Button>
      </div>
    </div>
  </form>
</template>
