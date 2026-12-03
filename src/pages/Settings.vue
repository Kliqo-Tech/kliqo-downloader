<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Bell, Download, FolderOpen, Gauge, Settings2, Shield } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import SettingRow from "@/components/layout/SettingRow.vue";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Select, type SelectOption } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { inTauri, IpcError } from "@/services/ipc";
import { useSettingsStore } from "@/stores/settings";
import type { AppSettings } from "@/types";

const { t } = useI18n();
const store = useSettingsStore();
const s = computed(() => store.settings);

async function save<K extends keyof AppSettings>(key: K, value: AppSettings[K]) {
  try {
    await store.update(key, value);
    toast.success(t("settings.saved"), { duration: 1500 });
  } catch (e) {
    toast.error(t("common.error"), { description: e instanceof IpcError ? e.message : String(e) });
  }
}

const bool = (v: string) => v === "true";
const toggle = (key: keyof AppSettings) => (v: boolean) => save(key, String(v) as never);

async function chooseFolder() {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const dir = await open({ directory: true, multiple: false, defaultPath: s.value.downloadDir || undefined });
  if (typeof dir === "string") await save("downloadDir", dir);
}

const themeOptions = computed<SelectOption[]>(() =>
  (["system", "light", "dark"] as const).map((v) => ({ value: v, label: t(`settings.themes.${v}`) })),
);
const languageOptions = computed<SelectOption[]>(() =>
  (["auto", "pt-BR", "en", "es"] as const).map((v) => ({ value: v, label: t(`settings.languages.${v}`) })),
);
const destinationOptions = computed<SelectOption[]>(() =>
  (["default", "ask"] as const).map((value) => ({
    value,
    label: t(`settings.destinations.${value}`),
  })),
);
const formatOptions = computed<SelectOption[]>(() => [
  { value: "mp4", label: t("newDownload.formats.mp4") },
  { value: "mp3", label: t("newDownload.formats.mp3") },
]);
const videoQualityOptions = computed<SelectOption[]>(() =>
  ["best", "2160", "1440", "1080", "720", "480", "360", "240"].map((v) => ({ value: v, label: t(`quality.${v}`) })),
);
const audioQualityOptions = computed<SelectOption[]>(() =>
  ["320", "256", "192", "128", "96", "64", "vbr"].map((v) => ({
    value: v,
    label: v === "vbr" ? t("quality.vbr") : t("quality.kbps", { n: v }),
  })),
);
const concurrencyOptions: SelectOption[] = ["1", "2", "3", "4", "5"].map((v) => ({ value: v, label: v }));
</script>

<template>
  <div>
    <PageHeader :title="t('settings.title')" :subtitle="t('settings.subtitle')" />

    <p v-if="!inTauri" class="mb-4 rounded-lg bg-warning/10 px-4 py-3 text-sm text-warning">
      {{ t("settings.unavailable") }}
    </p>

    <div class="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle class="flex items-center gap-2"><Settings2 class="size-4" />{{ t("settings.general") }}</CardTitle>
          <CardDescription>{{ t("settings.generalHint") }}</CardDescription>
        </CardHeader>
        <CardContent class="divide-y divide-border py-1">
          <SettingRow :label="t('settings.theme')" for="set-theme">
            <Select id="set-theme" :model-value="s.theme" :options="themeOptions" @update:model-value="(v) => save('theme', v as AppSettings['theme'])" />
          </SettingRow>
          <SettingRow :label="t('settings.language')" for="set-lang">
            <Select id="set-lang" :model-value="s.language" :options="languageOptions" @update:model-value="(v) => save('language', v as AppSettings['language'])" />
          </SettingRow>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle class="flex items-center gap-2"><Download class="size-4" />{{ t("settings.downloads") }}</CardTitle>
          <CardDescription>{{ t("settings.downloadsHint") }}</CardDescription>
        </CardHeader>
        <CardContent class="divide-y divide-border py-1">
          <SettingRow :label="t('settings.downloadDestination')" for="set-destination">
            <Select
              id="set-destination"
              :model-value="s.downloadDestination"
              :options="destinationOptions"
              @update:model-value="(v) => save('downloadDestination', v as AppSettings['downloadDestination'])"
            />
          </SettingRow>
          <SettingRow :label="t('settings.downloadDir')" :hint="s.downloadDir || '—'">
            <Button variant="secondary" class="w-full" :disabled="!inTauri" @click="chooseFolder">
              <FolderOpen />{{ t("settings.choose") }}
            </Button>
          </SettingRow>
          <SettingRow :label="t('settings.defaultFormat')" for="set-format">
            <Select id="set-format" :model-value="s.defaultFormat" :options="formatOptions" @update:model-value="(v) => save('defaultFormat', v as AppSettings['defaultFormat'])" />
          </SettingRow>
          <SettingRow :label="t('settings.defaultVideoQuality')" for="set-vq">
            <Select id="set-vq" :model-value="s.defaultVideoQuality" :options="videoQualityOptions" @update:model-value="(v) => save('defaultVideoQuality', v as string)" />
          </SettingRow>
          <SettingRow :label="t('settings.defaultAudioQuality')" for="set-aq">
            <Select id="set-aq" :model-value="s.defaultAudioQuality" :options="audioQualityOptions" @update:model-value="(v) => save('defaultAudioQuality', v as string)" />
          </SettingRow>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle class="flex items-center gap-2"><Gauge class="size-4" />{{ t("settings.performance") }}</CardTitle>
          <CardDescription>{{ t("settings.performanceHint") }}</CardDescription>
        </CardHeader>
        <CardContent class="py-1">
          <SettingRow :label="t('settings.maxConcurrent')" :hint="t('settings.maxConcurrentHint')" for="set-conc">
            <Select id="set-conc" :model-value="s.maxConcurrentDownloads" :options="concurrencyOptions" @update:model-value="(v) => save('maxConcurrentDownloads', v as string)" />
          </SettingRow>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle class="flex items-center gap-2"><Bell class="size-4" />{{ t("settings.notifications") }}</CardTitle>
          <CardDescription>{{ t("settings.notificationsHint") }}</CardDescription>
        </CardHeader>
        <CardContent class="divide-y divide-border py-1">
          <SettingRow :label="t('settings.notifyOnComplete')" for="set-nc">
            <div class="flex justify-end"><Switch id="set-nc" :model-value="bool(s.notifyOnComplete)" @update:model-value="toggle('notifyOnComplete')" /></div>
          </SettingRow>
          <SettingRow :label="t('settings.notifyOnFailure')" for="set-nf">
            <div class="flex justify-end"><Switch id="set-nf" :model-value="bool(s.notifyOnFailure)" @update:model-value="toggle('notifyOnFailure')" /></div>
          </SettingRow>
          <SettingRow :label="t('settings.clipboardWatch')" :hint="t('settings.clipboardWatchHint')" for="set-cb">
            <div class="flex justify-end"><Switch id="set-cb" :model-value="bool(s.clipboardWatch)" @update:model-value="toggle('clipboardWatch')" /></div>
          </SettingRow>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle class="flex items-center gap-2"><Shield class="size-4" />{{ t("settings.privacy") }}</CardTitle>
          <CardDescription>{{ t("settings.privacyHint") }}</CardDescription>
        </CardHeader>
        <CardContent class="py-1">
          <SettingRow :label="t('settings.keepHistory')" for="set-kh">
            <div class="flex justify-end"><Switch id="set-kh" :model-value="bool(s.keepHistory)" @update:model-value="toggle('keepHistory')" /></div>
          </SettingRow>
        </CardContent>
      </Card>
    </div>
  </div>
</template>
