<script setup lang="ts">
import { computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { AlertCircle, CheckCircle2, Download, HardDrive, Inbox } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import StatCard from "@/components/downloads/StatCard.vue";
import NewDownloadForm from "@/components/downloads/NewDownloadForm.vue";
import DownloadListItem from "@/components/downloads/DownloadListItem.vue";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { EmptyState } from "@/components/ui/empty-state";
import { Skeleton } from "@/components/ui/skeleton";
import { useAppStore } from "@/stores/app";
import { formatBytes } from "@/utils";

const { t, locale } = useI18n();
const app = useAppStore();

onMounted(() => {
  app.loadDashboard().catch((e) => toast.error(t("common.error"), { description: String(e?.message ?? e) }));
});

const n = (v: number | undefined) => (v === undefined ? null : v.toLocaleString(locale.value));
const cards = computed(() => [
  { icon: CheckCircle2, label: t("dashboard.completed"), value: n(app.stats?.completed) },
  { icon: Download, label: t("dashboard.inProgress"), value: n(app.stats?.inProgress) },
  { icon: AlertCircle, label: t("dashboard.failed"), value: n(app.stats?.failed), tone: "text-destructive" },
  {
    icon: HardDrive,
    label: t("dashboard.downloaded"),
    value: app.stats ? formatBytes(app.stats.totalBytes, locale.value) : null,
  },
]);

</script>

<template>
  <div>
    <PageHeader :title="t('dashboard.title')" :subtitle="t('dashboard.subtitle')" />

    <section class="grid grid-cols-2 gap-3 xl:grid-cols-4" :aria-label="t('dashboard.title')">
      <StatCard v-for="c in cards" :key="c.label" v-bind="c" />
    </section>

    <Card class="mt-4">
      <CardHeader>
        <CardTitle class="text-lg">{{ t("newDownload.title") }}</CardTitle>
      </CardHeader>
      <CardContent class="pt-4">
        <NewDownloadForm />
      </CardContent>
    </Card>

    <section class="mt-8">
      <div class="mb-2 flex items-center justify-between">
        <h2 class="text-lg font-semibold">{{ t("dashboard.recent") }}</h2>
        <RouterLink to="/history" class="text-sm text-muted-foreground hover:text-foreground">
          {{ t("dashboard.viewAll") }}
        </RouterLink>
      </div>

      <div v-if="app.recent === null" class="space-y-3 py-3">
        <div v-for="i in 2" :key="i" class="flex items-center gap-4">
          <Skeleton class="size-14 rounded-lg" />
          <div class="flex-1 space-y-2"><Skeleton class="h-4 w-1/2" /><Skeleton class="h-3 w-1/4" /></div>
        </div>
      </div>
      <EmptyState
        v-else-if="app.recent.length === 0"
        :icon="Inbox"
        :title="t('dashboard.noRecent')"
        :description="t('dashboard.noRecentHint')"
        class="rounded-xl border border-dashed border-border py-10"
      />
      <div v-else class="divide-y divide-border">
        <DownloadListItem v-for="item in app.recent.slice(0, 5)" :key="item.id" :item="item" :progress="app.downloadProgress[item.id]" />
      </div>
    </section>
  </div>
</template>
