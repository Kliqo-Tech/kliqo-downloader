<script setup lang="ts">
import { onKeyStroke, useMediaQuery } from "@vueuse/core";
import { watch } from "vue";
import AppTitlebar from "@/components/layout/AppTitlebar.vue";
import AppSidebar from "@/components/layout/AppSidebar.vue";
import { useUiStore } from "@/stores/ui";

const ui = useUiStore();

// Janelas estreitas recolhem a barra lateral automaticamente.
const narrow = useMediaQuery("(max-width: 960px)");
watch(narrow, (isNarrow) => (ui.sidebarCollapsed = isNarrow));

// ⌘B / Ctrl+B alterna a barra lateral.
onKeyStroke("b", (e) => {
  if (e.metaKey || e.ctrlKey) {
    e.preventDefault();
    ui.toggleSidebar();
  }
});
</script>

<template>
  <div class="flex h-full flex-col overflow-hidden bg-background">
    <AppTitlebar />
    <div class="flex min-h-0 flex-1">
      <AppSidebar />
      <main class="min-w-0 flex-1 overflow-y-auto">
        <div class="mx-auto w-full max-w-6xl px-6 pt-6 pb-10 lg:px-8">
          <RouterView v-slot="{ Component, route }">
            <Transition name="page" mode="out-in">
              <component :is="Component" :key="route.path" />
            </Transition>
          </RouterView>
        </div>
      </main>
    </div>
  </div>
</template>

<style scoped>
.page-enter-active,
.page-leave-active {
  transition:
    opacity 160ms ease,
    transform 160ms ease;
}
.page-enter-from {
  opacity: 0;
  transform: translateY(4px);
}
.page-leave-to {
  opacity: 0;
}
</style>
