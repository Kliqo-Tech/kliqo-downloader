<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { CheckCircle2, Download, RefreshCw, ShieldCheck, XCircle } from "lucide-vue-next";
import PageHeader from "@/components/layout/PageHeader.vue";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Progress } from "@/components/ui/progress";
import { useEngineInstall } from "@/composables/useEngineInstall";
import { useAppStore } from "@/stores/app";
import { inTauri } from "@/services/ipc";
import logo from "@/assets/logo.svg";

const { t } = useI18n();
const app = useAppStore();
const ENGINE_ORDER = ["yt-dlp", "ffmpeg", "ffprobe", "deno"] as const;
const engineOf = (id: string) => app.engines.find((e) => e.engine === id);
const { install, installMissing, progressOf } = useEngineInstall();
const canInstallSome = () => app.engines.some((e) => !e.available && e.installable);
</script>

<template>
  <div>
    <PageHeader :title="t('about.title')" />

    <Card>
      <CardContent class="flex items-center gap-5">
        <img :src="logo" alt="" class="size-16" />
        <div class="space-y-1">
          <p class="text-xl font-semibold">{{ t("app.name") }}</p>
          <p class="text-sm text-muted-foreground">
            {{ app.info ? t("about.version", { version: app.info.version }) : "—" }} · {{ t("app.slogan") }}
          </p>
          <p class="max-w-xl pt-1 text-sm text-muted-foreground">{{ t("about.description") }}</p>
        </div>
      </CardContent>
    </Card>

    <Card class="mt-4">
      <CardHeader class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{{ t("about.engines") }}</CardTitle>
        <div class="flex gap-1">
          <Button
            v-if="inTauri && !app.enginesLoading && canInstallSome()"
            size="sm"
            :disabled="app.isInstalling"
            @click="installMissing"
          >
            <Download />{{ t("engines.installMissing") }}
          </Button>
          <Button variant="ghost" size="sm" :disabled="!inTauri || app.enginesLoading || app.isInstalling" @click="app.checkEngines()">
            <RefreshCw :class="app.enginesLoading && 'animate-spin'" />{{ t("about.recheck") }}
          </Button>
        </div>
      </CardHeader>
      <CardContent class="divide-y divide-border py-1">
        <div v-for="id in ENGINE_ORDER" :key="id" class="flex min-h-14 items-center gap-3 py-3">
          <template v-if="app.enginesLoading && inTauri">
            <Skeleton class="size-4 rounded-full" /><Skeleton class="h-4 w-24" />
          </template>
          <template v-else>
            <CheckCircle2 v-if="engineOf(id)?.available" class="size-4 shrink-0 text-success" />
            <XCircle v-else class="size-4 shrink-0 text-muted-foreground" />
            <span class="w-20 shrink-0 font-mono text-sm">{{ id }}</span>

            <div v-if="id in app.installing" class="flex min-w-0 flex-1 items-center gap-3" aria-live="polite">
              <Progress
                :model-value="progressOf(app.installing[id]).percent"
                class="max-w-64"
                :class="progressOf(app.installing[id]).percent === null && 'animate-pulse'"
              />
              <span class="truncate text-xs text-muted-foreground tabular-nums">{{ progressOf(app.installing[id]).label }}</span>
            </div>
            <span
              v-else
              class="flex-1 truncate font-mono text-xs text-muted-foreground"
              :title="engineOf(id)?.path ?? ''"
              data-selectable
            >
              {{ engineOf(id)?.version ?? (inTauri ? t("engines.notFound") : t("engines.unavailable")) }}
            </span>

            <Badge v-if="engineOf(id)?.available && engineOf(id)?.source" variant="outline">
              {{ t(`engines.source.${engineOf(id)!.source}`) }}
            </Badge>
            <Button
              v-else-if="engineOf(id)?.installable && !(id in app.installing)"
              variant="secondary"
              size="sm"
              :disabled="app.isInstalling"
              @click="install(id)"
            >
              <Download />{{ t("engines.install") }}
            </Button>
          </template>
        </div>
        <p class="flex items-center gap-2 pt-3 pb-2 text-xs text-muted-foreground">
          <ShieldCheck class="size-3.5 shrink-0" />{{ t("engines.installNote") }}
        </p>
      </CardContent>
    </Card>

    <Card v-if="app.info" class="mt-4">
      <CardContent class="grid gap-3 text-sm sm:grid-cols-[10rem_1fr]">
        <span class="text-muted-foreground">{{ t("about.system") }}</span>
        <span class="font-mono text-xs leading-5">{{ app.info.os }} · {{ app.info.arch }}</span>
        <span class="text-muted-foreground">{{ t("about.dataDir") }}</span>
        <span class="font-mono text-xs leading-5 break-all" data-selectable>{{ app.info.dataDir }}</span>
      </CardContent>
    </Card>

    <div class="mt-6 space-y-2 text-xs text-muted-foreground">
      <p>{{ t("about.legal") }}</p>
      <p>{{ t("about.licenses") }}</p>
    </div>
  </div>
</template>
