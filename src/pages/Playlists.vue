<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { ListVideo } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import { EmptyState } from "@/components/ui/empty-state";

const { t } = useI18n();
</script>

<template>
  <div>
    <PageHeader :title="t('playlists.title')" :subtitle="t('playlists.subtitle')" />
    <EmptyState
      :icon="ListVideo"
      :title="t('playlists.empty')"
      :description="t('playlists.emptyHint')"
      class="rounded-xl border border-dashed border-border py-16"
    />
  </div>
</template>
