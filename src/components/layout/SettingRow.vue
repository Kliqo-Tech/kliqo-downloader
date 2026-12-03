<script setup lang="ts">
defineProps<{ label: string; hint?: string; for?: string }>();
</script>

<template>
  <div class="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between sm:gap-8">
    <div class="min-w-0 space-y-0.5">
      <label :for="$props.for" class="text-sm font-medium">{{ label }}</label>
      <p v-if="hint" class="text-xs text-muted-foreground">{{ hint }}</p>
    </div>
    <div class="shrink-0 sm:w-72"><slot /></div>
  </div>
</template>
