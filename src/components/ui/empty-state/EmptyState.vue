<script setup lang="ts">
import type { Component, HTMLAttributes } from "vue";
import { cn } from "@/utils";

const props = defineProps<{ icon: Component; title: string; description?: string; class?: HTMLAttributes["class"] }>();
</script>

<template>
  <div :class="cn('flex flex-col items-center justify-center gap-3 px-6 py-12 text-center', props.class)">
    <div class="grid size-12 place-content-center rounded-xl bg-secondary text-muted-foreground">
      <component :is="icon" class="size-5" />
    </div>
    <div class="space-y-1">
      <p class="text-sm font-medium">{{ title }}</p>
      <p v-if="description" class="mx-auto max-w-sm text-sm text-muted-foreground">{{ description }}</p>
    </div>
    <slot />
  </div>
</template>
