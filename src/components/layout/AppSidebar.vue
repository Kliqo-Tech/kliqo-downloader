<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { routes } from "@/router";
import { useUiStore } from "@/stores/ui";
import { useAppStore } from "@/stores/app";
import { inTauri } from "@/services/ipc";
import { cn } from "@/utils";
import logo from "@/assets/logo.svg";

const { t } = useI18n();
const ui = useUiStore();
const app = useAppStore();

const groups = computed(() => {
  const items = routes.filter((r) => r.meta?.group);
  return (["management", "system"] as const).map((g) => ({ id: g, items: items.filter((r) => r.meta!.group === g) }));
});

const engineState = computed(() => {
  if (!inTauri) return { tone: "bg-muted-foreground", label: t("engines.unavailable") };
  if (app.enginesLoading) return { tone: "bg-muted-foreground animate-pulse", label: t("engines.checking") };
  return app.enginesReady
    ? { tone: "bg-success", label: t("engines.operational") }
    : { tone: "bg-warning", label: t("engines.missing") };
});
</script>

<template>
  <aside
    :class="
      cn(
        'flex shrink-0 flex-col border-r border-sidebar-border bg-sidebar transition-[width] duration-200 ease-out',
        ui.sidebarCollapsed ? 'w-[68px]' : 'w-60',
      )
    "
  >
    <div class="flex h-16 items-center gap-2.5 px-5">
      <img :src="logo" alt="" class="size-7 shrink-0" />
      <span v-show="!ui.sidebarCollapsed" class="text-[17px] font-semibold tracking-tight">Kliqo</span>
    </div>

    <nav class="flex flex-1 flex-col gap-6 overflow-y-auto px-3 pt-2" aria-label="Principal">
      <div v-for="(group, gi) in groups" :key="group.id" class="flex flex-col gap-0.5">
        <div v-if="gi > 0" class="mx-2 mb-4 border-t border-sidebar-border" />
        <p
          v-show="!ui.sidebarCollapsed"
          class="px-2.5 pb-2 text-[11px] font-medium tracking-wider text-muted-foreground uppercase"
        >
          {{ t(`nav.${group.id}`) }}
        </p>
        <RouterLink
          v-for="item in group.items"
          :key="item.path"
          v-slot="{ isExactActive, href, navigate }"
          :to="item.path"
          custom
        >
          <a
            :href="href"
            :title="ui.sidebarCollapsed ? t(item.meta!.titleKey) : undefined"
            :aria-current="isExactActive ? 'page' : undefined"
            :class="
              cn(
                'flex h-10 items-center gap-3 rounded-lg px-2.5 text-sm font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50',
                isExactActive
                  ? 'bg-accent text-accent-foreground'
                  : 'text-muted-foreground hover:bg-secondary hover:text-foreground',
                ui.sidebarCollapsed && 'justify-center px-0',
              )
            "
            @click="navigate"
          >
            <component :is="item.meta!.icon" class="size-[18px] shrink-0" />
            <span v-show="!ui.sidebarCollapsed" class="truncate">{{ t(item.meta!.titleKey) }}</span>
          </a>
        </RouterLink>
      </div>
    </nav>

    <div class="space-y-1.5 px-5 py-5 text-xs text-muted-foreground" :class="ui.sidebarCollapsed && 'px-0 text-center'">
      <RouterLink
        to="/about"
        class="flex items-center gap-2 rounded hover:text-foreground"
        :class="ui.sidebarCollapsed && 'justify-center'"
        :title="engineState.label"
      >
        <span class="size-2 shrink-0 rounded-full" :class="engineState.tone" />
        <span v-show="!ui.sidebarCollapsed" class="truncate">{{ engineState.label }}</span>
      </RouterLink>
      <p v-if="app.info" v-show="!ui.sidebarCollapsed">{{ t("about.version", { version: app.info.version }) }}</p>
    </div>
  </aside>
</template>
