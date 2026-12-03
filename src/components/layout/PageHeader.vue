<script setup lang="ts">
defineProps<{ title: string; subtitle?: string }>();
</script>

<template>
  <header class="mb-6 flex flex-wrap items-end justify-between gap-4">
    <div class="space-y-1.5">
      <h1 class="text-[28px] leading-tight font-bold tracking-tight">{{ title }}</h1>
      <p v-if="subtitle" class="text-[15px] text-muted-foreground">{{ subtitle }}</p>
    </div>
    <slot name="actions" />
  </header>
</template>
