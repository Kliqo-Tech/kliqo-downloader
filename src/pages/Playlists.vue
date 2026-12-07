<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { ListVideo, LoaderCircle } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { api, inTauri, IpcError } from "@/services/ipc";
import { useSettingsStore } from "@/stores/settings";
import type { Playlist } from "@/types";

const { t } = useI18n();
const store = useSettingsStore();
const url = ref("");
const playlist = ref<Playlist | null>(null);
const selected = ref<string[]>([]);
const loading = ref(false);
const adding = ref(false);
const format = ref<"mp4" | "mp3">(store.settings.defaultFormat === "mp3" ? "mp3" : "mp4");
const formats = computed(() => ["mp4", "mp3"].map((value) => ({ value, label: t(`newDownload.formats.${value}`) })));
watch(url, () => {
  playlist.value = null;
  selected.value = [];
});

async function inspect() {
  const input = url.value;
  loading.value = true;
  playlist.value = null;
  selected.value = [];
  try {
    const result = await api.inspectPlaylist(input);
    if (input !== url.value) return;
    playlist.value = result;
    selected.value = result.items.map((item) => item.url);
  } catch {
    toast.error(t("playlists.lookupError"));
  } finally {
    loading.value = false;
  }
}

async function enqueue() {
  if (!playlist.value || adding.value) return;
  const title = playlist.value.title;
  const items = playlist.value.items.filter((item) => selected.value.includes(item.url));
  const quality = format.value === "mp3" ? store.settings.defaultAudioQuality : store.settings.defaultVideoQuality;
  const mediaFormat = format.value;
  adding.value = true;
  try {
    let destination: string | undefined;
    if (store.settings.downloadDestination === "ask") {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const folder = await open({ directory: true, multiple: false, defaultPath: store.settings.downloadDir || undefined });
      if (typeof folder !== "string") return;
      destination = folder;
    }
    const count = await api.enqueuePlaylist({ title, items, format: mediaFormat, quality, destination });
    toast.success(t("playlists.added", { count }));
    selected.value = [];
  } catch (error) {
    const key = error instanceof IpcError ? `newDownload.errors.${error.code}` : "common.error";
    toast.error(t(key, t("common.error")));
  } finally {
    adding.value = false;
  }
}
</script>

<template>
  <PageHeader :title="t('playlists.title')" :subtitle="t('playlists.subtitle')" />
  <form class="mb-5 flex flex-wrap gap-2" @submit.prevent="inspect">
    <Input v-model="url" type="url" class="flex-1 basis-56" :placeholder="t('playlists.url')" :aria-label="t('playlists.url')" />
    <Button type="submit" :disabled="!inTauri || !url.trim() || loading || adding">
      <LoaderCircle v-if="loading" class="animate-spin" />
      <ListVideo v-else />
      {{ t('playlists.lookup') }}
    </Button>
  </form>
  <section v-if="playlist" class="space-y-3">
    <h2 class="text-lg font-semibold">{{ playlist.title }}</h2>
    <p v-if="playlist.limited" class="text-sm text-muted-foreground">{{ t('playlists.limited') }}</p>
    <div class="flex flex-wrap items-center gap-2">
      <Button type="button" variant="outline" :disabled="adding" @click="selected = playlist.items.map((item) => item.url)">{{ t('playlists.selectAll') }}</Button>
      <Button type="button" variant="outline" :disabled="adding" @click="selected = []">{{ t('playlists.clearSelection') }}</Button>
      <Select v-model="format" :options="formats" :aria-label="t('newDownload.format')" />
      <Button type="button" :disabled="!selected.length || adding" @click="enqueue">{{ t('playlists.enqueue', { count: selected.length }) }}</Button>
    </div>
    <ul class="max-h-[55vh] divide-y divide-border overflow-y-auto">
      <li v-for="item in playlist.items" :key="item.url">
        <label class="flex cursor-pointer items-center gap-3 px-2 py-2.5">
          <input v-model="selected" type="checkbox" :value="item.url" :disabled="adding" />
          <span>{{ item.title }}</span>
        </label>
      </li>
    </ul>
  </section>
</template>
