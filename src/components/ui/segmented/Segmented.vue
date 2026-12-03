<script setup lang="ts" generic="T extends string">
import type { HTMLAttributes } from "vue";
import { ToggleGroupItem, ToggleGroupRoot } from "reka-ui";
import { cn } from "@/utils";
import type { SegmentedOption } from ".";

const props = defineProps<{ options: SegmentedOption<T>[]; class?: HTMLAttributes["class"]; ariaLabel?: string }>();
const model = defineModel<T>({ required: true });

function onUpdate(value: unknown) {
  // Impede desmarcar: um formato sempre fica selecionado.
  if (typeof value === "string" && value) model.value = value as T;
}
</script>

<template>
  <ToggleGroupRoot
    type="single"
    :model-value="model"
    :aria-label="ariaLabel"
    :class="cn('inline-flex items-center gap-1', props.class)"
    @update:model-value="onUpdate"
  >
    <ToggleGroupItem
      v-for="opt in options"
      :key="opt.value"
      :value="opt.value"
      class="h-10 rounded-full px-5 text-sm font-medium text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 data-[state=on]:bg-secondary data-[state=on]:text-foreground"
    >
      {{ opt.label }}
    </ToggleGroupItem>
  </ToggleGroupRoot>
</template>
