import { defineStore } from "pinia";
import { ref } from "vue";
import { api, inTauri } from "@/services/ipc";
import type { AppSettings } from "@/types";

const THEME_KEY = "kliqo.theme";

/** Padrões espelhados de `domain/settings.rs`, usados até o backend responder. */
const DEFAULTS: AppSettings = {
  theme: (localStorage.getItem(THEME_KEY) as AppSettings["theme"]) ?? "system",
  language: "auto",
  downloadDir: "",
  downloadDestination: "default",
  defaultFormat: "mp4",
  defaultVideoQuality: "1080",
  defaultAudioQuality: "320",
  maxConcurrentDownloads: "2",
  notifyOnComplete: "true",
  notifyOnFailure: "true",
  clipboardWatch: "false",
  keepHistory: "true",
};

export const useSettingsStore = defineStore("settings", () => {
  const settings = ref<AppSettings>({ ...DEFAULTS });
  const loaded = ref(false);

  async function load() {
    if (inTauri) {
      settings.value = { ...DEFAULTS, ...(await api.getSettings()) };
    }
    localStorage.setItem(THEME_KEY, settings.value.theme);
    loaded.value = true;
  }

  /** Persiste no backend e só então atualiza o estado local. */
  async function update<K extends keyof AppSettings>(key: K, value: AppSettings[K]) {
    if (inTauri) await api.setSetting(key, value);
    settings.value[key] = value;
    if (key === "theme") localStorage.setItem(THEME_KEY, String(value));
  }

  return { settings, loaded, load, update };
});
