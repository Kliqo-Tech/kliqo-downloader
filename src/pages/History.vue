<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { History, Search } from "lucide-vue-next";
import DownloadListItem from "@/components/downloads/DownloadListItem.vue";
import PageHeader from "@/components/layout/PageHeader.vue";
import { EmptyState } from "@/components/ui/empty-state";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { useDownloadList } from "@/composables/useDownloadList";

const { t } = useI18n();
const { search, query, status, items } = useDownloadList(true);
const statuses = computed(() => [
  { value: "all", label: t("history.allStatuses") },
  ...["completed", "failed", "cancelled"].map((value) => ({ value, label: t(`status.${value}`) })),
]);
</script>

<template>
  <div>
    <PageHeader :title="t('history.title')" :subtitle="t('history.subtitle')" />
    <div class="relative mb-4 max-w-sm" role="search">
      <Search aria-hidden="true" class="pointer-events-none absolute left-3.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        v-model="search" type="search" class="pl-10"
        :aria-label="t('downloads.search')" :placeholder="t('downloads.search')"
      />
    </div>
    <Select class="mb-4 max-w-sm" :model-value="status || 'all'" :options="statuses"
      :aria-label="t('history.filterStatus')" @update:model-value="(value) => status = value === 'all' ? '' : String(value)" />
    <div v-if="items?.length" class="divide-y divide-border">
      <DownloadListItem v-for="item in items" :key="item.id" :item="item" />
    </div>
    <EmptyState
      v-else-if="items"
      :icon="query || status ? Search : History"
      :title="t(query || status ? 'downloads.noResults' : 'history.empty')"
      :description="t(query || status ? 'downloads.noResultsHint' : 'history.emptyHint')"
      class="rounded-xl border border-dashed border-border py-16"
    />
  </div>
</template>
