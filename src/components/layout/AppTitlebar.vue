<script setup lang="ts">
import { PanelLeft } from "lucide-vue-next";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { platform, modKey } from "@/composables/usePlatform";
import { inTauri } from "@/services/ipc";
import { useUiStore } from "@/stores/ui";

const { t } = useI18n();
const ui = useUiStore();

// No macOS a janela usa barra de título sobreposta; os semáforos ficam à esquerda.
const overlayTitlebar = platform.isMac && inTauri;

async function onDoubleClick() {
  if (!inTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().toggleMaximize();
}
</script>

<template>
  <header
    data-tauri-drag-region
    class="relative flex h-11 shrink-0 items-center border-b border-sidebar-border bg-sidebar pr-2"
    :class="overlayTitlebar ? 'pl-20' : 'pl-3'"
    @dblclick="onDoubleClick"
  >
    <span
      data-tauri-drag-region
      class="pointer-events-none absolute inset-x-0 text-center text-[13px] font-medium text-muted-foreground"
    >
      {{ t("app.name") }}
    </span>
    <div class="ml-auto">
      <Button
        variant="ghost"
        size="icon-sm"
        class="relative text-muted-foreground"
        :aria-label="t('nav.toggleSidebar')"
        :title="`${t('nav.toggleSidebar')} (${modKey}B)`"
        :aria-pressed="!ui.sidebarCollapsed"
        @click="ui.toggleSidebar()"
      >
        <PanelLeft />
      </Button>
    </div>
  </header>
</template>
