<script setup lang="ts">
import { computed, onMounted } from "vue";
import { toast } from "vue-sonner";
import DownloadListItem from "@/components/downloads/DownloadListItem.vue";
import { useAppStore } from "@/stores/app";
import { useI18n } from "vue-i18n";
import { History } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import { EmptyState } from "@/components/ui/empty-state";

const { t } = useI18n();
const app = useAppStore();
const terminal = ["completed", "failed", "cancelled"];
const items = computed(() => app.recent?.filter((item) => terminal.includes(item.status)));
onMounted(() => {
  app.loadDashboard().catch(() => toast.error(t("common.error")));
});
</script>

<template>
  <div>
    <PageHeader :title="t('history.title')" :subtitle="t('history.subtitle')" />
    <div v-if="items?.length" class="divide-y divide-border">
      <DownloadListItem v-for="item in items" :key="item.id" :item="item" />
    </div>
    <EmptyState
      v-else-if="items"
      :icon="History"
      :title="t('history.empty')"
      :description="t('history.emptyHint')"
      class="rounded-xl border border-dashed border-border py-16"
    />
  </div>
</template>
