import { watchEffect } from "vue";
import { usePreferredDark } from "@vueuse/core";
import { useSettingsStore } from "@/stores/settings";

/** Aplica o tema escolhido (claro, escuro ou acompanhando o sistema). */
export function useTheme() {
  const settings = useSettingsStore();
  const systemDark = usePreferredDark();

  watchEffect(() => {
    const pref = settings.settings.theme;
    const dark = pref === "dark" || (pref === "system" && systemDark.value);
    document.documentElement.classList.toggle("dark", dark);
    document.documentElement.style.colorScheme = dark ? "dark" : "light";
  });
}
