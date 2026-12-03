<script setup lang="ts">
import type { HTMLAttributes } from "vue";
import { CheckboxIndicator, CheckboxRoot } from "reka-ui";
import { Check, Minus } from "lucide-vue-next";
import { cn } from "@/utils";

const props = defineProps<{ class?: HTMLAttributes["class"]; id?: string; disabled?: boolean }>();
const model = defineModel<boolean | "indeterminate">({ default: false });
</script>

<template>
  <CheckboxRoot
    :id="id"
    v-model="model"
    :disabled="disabled"
    :class="
      cn(
        'peer grid size-5 shrink-0 place-content-center rounded-full border border-input transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 data-[state=checked]:border-foreground data-[state=checked]:bg-foreground data-[state=checked]:text-background data-[state=indeterminate]:border-foreground data-[state=indeterminate]:bg-foreground data-[state=indeterminate]:text-background',
        props.class,
      )
    "
  >
    <CheckboxIndicator class="grid place-content-center">
      <Minus v-if="model === 'indeterminate'" class="size-3.5" :stroke-width="3" />
      <Check v-else class="size-3.5" :stroke-width="3" />
    </CheckboxIndicator>
  </CheckboxRoot>
</template>
