<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { RefreshCw } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import { EmptyState } from "@/components/ui/empty-state";

const { t } = useI18n();
</script>

<template>
  <div>
    <PageHeader :title="t('converter.title')" :subtitle="t('converter.subtitle')" />
    <EmptyState
      :icon="RefreshCw"
      :title="t('converter.soon')"
      :description="t('converter.soonHint')"
      class="rounded-xl border border-dashed border-border py-16"
    />
  </div>
</template>
