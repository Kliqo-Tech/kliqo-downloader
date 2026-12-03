<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import { cn } from "@/utils";

const props = defineProps<{ class?: HTMLAttributes["class"] }>();
</script>

<template>
  <div data-slot="card-header" :class="cn('flex flex-col gap-1 p-5 pb-0', props.class)">
    <slot />
  </div>
</template>
