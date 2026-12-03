import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";
import { LayoutDashboard, Download, ListVideo, History, RefreshCw, Settings, Info } from "lucide-vue-next";
import type { Component } from "vue";

declare module "vue-router" {
  interface RouteMeta {
    /** Chave de tradução do título da rota. */
    titleKey: string;
    icon: Component;
    group: "management" | "system";
  }
}

export const routes: RouteRecordRaw[] = [
  { path: "/", name: "dashboard", component: () => import("@/pages/Dashboard.vue"), meta: { titleKey: "nav.dashboard", icon: LayoutDashboard, group: "management" } },
  { path: "/downloads", name: "downloads", component: () => import("@/pages/Downloads.vue"), meta: { titleKey: "nav.downloads", icon: Download, group: "management" } },
  { path: "/playlists", name: "playlists", component: () => import("@/pages/Playlists.vue"), meta: { titleKey: "nav.playlists", icon: ListVideo, group: "management" } },
  { path: "/history", name: "history", component: () => import("@/pages/History.vue"), meta: { titleKey: "nav.history", icon: History, group: "management" } },
  { path: "/converter", name: "converter", component: () => import("@/pages/Converter.vue"), meta: { titleKey: "nav.converter", icon: RefreshCw, group: "management" } },
  { path: "/settings", name: "settings", component: () => import("@/pages/Settings.vue"), meta: { titleKey: "nav.settings", icon: Settings, group: "system" } },
  { path: "/about", name: "about", component: () => import("@/pages/About.vue"), meta: { titleKey: "nav.about", icon: Info, group: "system" } },
  { path: "/:pathMatch(.*)*", redirect: "/" },
];

// Hash history: funciona igual em dev e no pacote, sem depender de fallback do servidor.
export const router = createRouter({ history: createWebHashHistory(), routes });
