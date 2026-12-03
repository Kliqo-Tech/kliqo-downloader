<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import { cn } from "@/utils";

const props = defineProps<{ class?: HTMLAttributes["class"] }>();
</script>

<template>
  <div data-slot="card" :class="cn('rounded-xl bg-card text-card-foreground border border-border/60 dark:border-transparent', props.class)">
    <slot />
  </div>
</template>
