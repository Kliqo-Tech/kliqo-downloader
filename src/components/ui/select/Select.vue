<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import {
  SelectContent,
  SelectIcon,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from "reka-ui";
import { Check, ChevronDown } from "lucide-vue-next";
import { cn } from "@/utils";
import type { SelectOption } from ".";

const props = defineProps<{
  options: SelectOption[];
  placeholder?: string;
  disabled?: boolean;
  id?: string;
  class?: HTMLAttributes["class"];
}>();
const model = defineModel<string>();
</script>

<template>
  <SelectRoot v-model="model" :disabled="disabled">
    <SelectTrigger
      :id="id"
      :class="
        cn(
          'flex h-11 w-full items-center justify-between gap-2 rounded-lg bg-secondary px-3.5 text-left text-sm transition-[box-shadow,background-color] outline-none hover:bg-secondary/80 focus-visible:ring-[3px] focus-visible:ring-ring/40 disabled:cursor-not-allowed disabled:opacity-50 data-[placeholder]:text-muted-foreground',
          props.class,
        )
      "
    >
      <SelectValue :placeholder="placeholder" class="truncate" />
      <SelectIcon as-child>
        <ChevronDown class="size-4 text-muted-foreground" />
      </SelectIcon>
    </SelectTrigger>
    <SelectPortal>
      <SelectContent
        position="popper"
        :side-offset="6"
        class="z-50 max-h-[--reka-select-content-available-height] w-[--reka-select-trigger-width] min-w-[10rem] overflow-hidden rounded-lg border border-border bg-popover p-1 text-popover-foreground shadow-xl data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95"
      >
        <SelectViewport>
          <SelectItem
            v-for="opt in options"
            :key="opt.value"
            :value="opt.value"
            :disabled="opt.disabled"
            class="relative flex cursor-default items-center gap-2 rounded-md py-2 pr-8 pl-2.5 text-sm outline-none select-none data-[disabled]:pointer-events-none data-[disabled]:opacity-50 data-[highlighted]:bg-secondary"
          >
            <SelectItemText>{{ opt.label }}</SelectItemText>
            <span v-if="opt.description" class="text-xs text-muted-foreground">{{ opt.description }}</span>
            <SelectItemIndicator class="absolute right-2.5 inline-flex">
              <Check class="size-4" />
            </SelectItemIndicator>
          </SelectItem>
        </SelectViewport>
      </SelectContent>
    </SelectPortal>
  </SelectRoot>
</template>
