<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Download, Search } from "lucide-vue-next";
import DownloadListItem from "@/components/downloads/DownloadListItem.vue";
import PageHeader from "@/components/layout/PageHeader.vue";
import { EmptyState } from "@/components/ui/empty-state";
import { Input } from "@/components/ui/input";
import { api, inTauri } from "@/services/ipc";
import { useAppStore } from "@/stores/app";
import type { DownloadSummary } from "@/types";

const { t } = useI18n();
const app = useAppStore();
const search = ref("");
const downloads = ref<DownloadSummary[] | null>(inTauri ? null : []);

const normalize = (value: string) => value.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
const query = computed(() => normalize(search.value.trim()));
const items = computed(() => downloads.value?.filter((item) => {
  const filename = item.outputPath?.split(/[/\\]/).at(-1);
  return normalize(filename ?? `${item.title}.${item.format}`).includes(query.value)
    || normalize(item.title).includes(query.value);
}));

watch(() => app.downloadsRevision, async (_, __, onCleanup) => {
  if (!inTauri) return;
  let valid = true;
  onCleanup(() => { valid = false; });
  try {
    const result = await api.listDownloads();
    if (valid) downloads.value = result;
  } catch {
    if (valid) toast.error(t("common.error"));
  }
}, { immediate: true });
</script>

<template>
  <div>
    <PageHeader :title="t('downloads.title')" :subtitle="t('downloads.subtitle')" />
    <div class="relative mb-4 max-w-sm" role="search">
      <Search aria-hidden="true" class="pointer-events-none absolute left-3.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        v-model="search" type="search" class="pl-10"
        :aria-label="t('downloads.search')" :placeholder="t('downloads.search')"
      />
    </div>
    <div v-if="items?.length" class="divide-y divide-border">
      <DownloadListItem v-for="item in items" :key="item.id" :item="item" :progress="app.downloadProgress[item.id]" />
    </div>
    <EmptyState
      v-else-if="items"
      :icon="query ? Search : Download"
      :title="t(query ? 'downloads.noResults' : 'downloads.empty')"
      :description="t(query ? 'downloads.noResultsHint' : 'downloads.emptyHint')"
      class="rounded-xl border border-dashed border-border py-16"
    />
  </div>
</template>
