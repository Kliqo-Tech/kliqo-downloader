<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import { ProgressIndicator, ProgressRoot } from "reka-ui";
import { cn } from "@/utils";

const props = withDefaults(defineProps<{ modelValue?: number | null; class?: HTMLAttributes["class"] }>(), {
  modelValue: 0,
});
</script>

<template>
  <ProgressRoot
    :model-value="modelValue"
    :class="cn('relative h-1.5 w-full overflow-hidden rounded-full bg-secondary', props.class)"
  >
    <ProgressIndicator
      class="h-full w-full flex-1 rounded-full bg-primary transition-transform duration-300 ease-out"
      :style="`transform: translateX(-${100 - (modelValue ?? 0)}%);`"
    />
  </ProgressRoot>
</template>
