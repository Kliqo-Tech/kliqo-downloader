<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { Download, Search } from "lucide-vue-next";
import DownloadListItem from "@/components/downloads/DownloadListItem.vue";
import PageHeader from "@/components/layout/PageHeader.vue";
import { EmptyState } from "@/components/ui/empty-state";
import { Input } from "@/components/ui/input";
import { useDownloadList } from "@/composables/useDownloadList";

const { t } = useI18n();
const { app, search, query, items } = useDownloadList();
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
