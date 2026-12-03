<script setup lang="ts">
import type { Component } from "vue";
import { Skeleton } from "@/components/ui/skeleton";

defineProps<{ icon: Component; label: string; value: string | null; tone?: string }>();
</script>

<template>
  <div class="flex flex-col gap-3 rounded-xl border border-border/60 bg-card p-4 dark:border-transparent">
    <component :is="icon" class="size-5" :class="tone ?? 'text-accent-foreground'" />
    <div class="space-y-1">
      <Skeleton v-if="value === null" class="h-8 w-16" />
      <p v-else class="text-[28px] leading-none font-bold tracking-tight tabular-nums">{{ value }}</p>
      <p class="text-sm text-muted-foreground">{{ label }}</p>
    </div>
  </div>
</template>
