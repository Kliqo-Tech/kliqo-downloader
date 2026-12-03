<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import { cn } from "@/utils";

const props = defineProps<{ class?: HTMLAttributes["class"]; invalid?: boolean }>();
const model = defineModel<string>({ default: "" });
</script>

<template>
  <input
    v-model="model"
    data-slot="input"
    :aria-invalid="invalid || undefined"
    :class="
      cn(
        'flex h-11 w-full min-w-0 rounded-lg border border-input bg-transparent px-3.5 text-sm transition-[border-color,box-shadow] outline-none placeholder:text-muted-foreground',
        'focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/30',
        'aria-invalid:border-destructive aria-invalid:ring-destructive/20',
        'disabled:cursor-not-allowed disabled:opacity-50',
        props.class,
      )
    "
  />
</template>
