<script setup lang="ts">
import { onMounted, watch } from "vue";
import { Toaster } from "vue-sonner";
import "vue-sonner/style.css";
import AppLayout from "@/layouts/AppLayout.vue";
import { useTheme } from "@/composables/useTheme";
import { useSettingsStore } from "@/stores/settings";
import { useAppStore } from "@/stores/app";
import { resolveLocale, setLocale } from "@/locales";

const settings = useSettingsStore();
const app = useAppStore();

useTheme();
watch(() => settings.settings.language, (lang) => setLocale(resolveLocale(lang)), { immediate: true });

onMounted(async () => {
  await Promise.allSettled([settings.load(), app.loadInfo()]);
  // Verificação dos motores roda em segundo plano; não bloqueia a interface.
  void app.checkEngines();
});
</script>

<template>
  <AppLayout />
  <Toaster position="bottom-right" :theme="settings.settings.theme" rich-colors close-button />
</template>
