<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import { cn } from "@/utils";

const props = defineProps<{ class?: HTMLAttributes["class"] }>();
</script>

<template>
  <h3 data-slot="card-title" :class="cn('text-base font-semibold leading-tight', props.class)">
    <slot />
  </h3>
</template>
