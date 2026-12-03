import { defineStore } from "pinia";
import { useLocalStorage } from "@vueuse/core";

/** Preferências de interface que não precisam ir para o banco. */
export const useUiStore = defineStore("ui", () => {
  const sidebarCollapsed = useLocalStorage("kliqo.sidebarCollapsed", false);

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
  }

  return { sidebarCollapsed, toggleSidebar };
});
