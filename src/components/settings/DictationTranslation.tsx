import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { currentLocale, t } from "@/i18n";
import {
  cancelTranslationInstall, downloadTranslation, getTranslationSettings, removeTranslation,
  setTranslationEnabled, type SpeechMode, type TranslationProgress, type TranslationSettings,
} from "@/lib/tauri";

interface Props {
  activeMode: SpeechMode;
  language?: string;
  disabled: boolean;
}

function size(bytes: number) {
  return new Intl.NumberFormat(currentLocale(), {
    style: "unit", unit: bytes >= 1e9 ? "gigabyte" : "megabyte", maximumFractionDigits: 2,
  }).format(bytes / (bytes >= 1e9 ? 1e9 : 1e6));
}

export function DictationTranslation({ activeMode, language, disabled }: Props) {
  const [settings, setSettings] = useState<TranslationSettings | null>(null);
  const [loadError, setLoadError] = useState(false);
  const [operation, setOperation] = useState<"install" | "change" | null>(null);
  const [progress, setProgress] = useState<TranslationProgress | null>(null);
  const request = useRef(0);
  const refresh = useCallback(async () => {
    const current = ++request.current;
    try {
      const next = await getTranslationSettings();
      if (request.current === current) {
        setSettings(next);
        setLoadError(false);
      }
    } catch {
      if (request.current === current) setLoadError(true);
    }
  }, []);

  useEffect(() => {
    void refresh();
    return () => { request.current++; };
  }, [activeMode, language, refresh]);

  const installing = operation === "install" || settings?.status === "installing";
  useEffect(() => {
    // After revisiting the page the original IPC progress channel may be gone.
    if (settings?.status !== "installing" || operation) return;
    const timer = setTimeout(() => { void refresh(); }, 750);
    return () => clearTimeout(timer);
  }, [settings, operation, refresh]);

  async function run(kind: "install" | "change", action: () => Promise<void>) {
    setOperation(kind);
    setProgress(null);
    try {
      await action();
    } catch (error) {
      toast.error(String(error));
    } finally {
      await refresh();
      setOperation(null);
      setProgress(null);
    }
  }

  const ready = settings?.status === "ready";
  const supported = !!settings && settings.status !== "unavailable";
  const locked = disabled || operation !== null || installing || loadError;
  const displayProgress = progress ?? (settings?.status === "installing" && settings.partial_bytes > 0
    ? { stage: "download", bytes: settings.partial_bytes, total: settings.download_bytes }
    : null);
  return (
    <section className="space-y-3 rounded-lg border p-4" data-tour="dictation-translation"
      aria-labelledby="dictation-translation-label">
      <div className="flex items-center justify-between gap-3">
        <Label id="dictation-translation-label" htmlFor="dictation-translation">{t("Translate dictation into English")}</Label>
        <Switch id="dictation-translation" checked={settings?.enabled ?? false}
          disabled={locked || !settings || (!settings.enabled && (!ready || !settings.eligible))}
          onCheckedChange={enabled => void run("change", () => setTranslationEnabled(enabled))} />
      </div>
      <p className="text-sm text-muted-foreground">
        {t("Speak Russian. Glagol inserts English using a local model.")}
      </p>
      {loadError && <div className="flex flex-wrap items-center gap-2">
        <p role="alert" className="text-sm text-destructive">{t("Could not read translation settings.")}</p>
        <Button size="sm" variant="outline" onClick={() => void refresh()}>{t("Retry")}</Button>
      </div>}
      {!settings && !loadError && <p role="status" className="text-sm">{t("Checking translation files…")}</p>}
      {settings?.status === "unavailable" && <p className="text-sm">{t("Translation requires Windows x64 and an AVX2 processor.")}</p>}
      {supported && settings && <>
        <p className="text-xs text-muted-foreground">
          {t("Tencent Hy-MT3 1.8B · Apache 2.0 · {p0} download", { p0: size(settings.download_bytes) })}
        </p>
        {!settings.eligible && <p className="text-sm">{t("Select local recognition and Russian to use translation.")}</p>}
        {settings.status === "repair" && <p role="alert" className="text-sm text-destructive">
          {t("Translation files need repair.")}
        </p>}
        {ready && <p className="text-sm">{t("Translation model ready")}</p>}
        {installing ? <div role="status" className="space-y-2">
          <p className="text-sm">{displayProgress?.stage === "download" && displayProgress.bytes < displayProgress.total
            ? t("Downloaded {p0} of {p1}", { p0: size(displayProgress.bytes), p1: size(displayProgress.total) })
            : displayProgress ? t("Verifying and installing components…") : t("Translation model installation")}</p>
          <progress className="h-2 w-full accent-primary" value={displayProgress?.bytes}
            max={displayProgress?.total} aria-label={t("Translation model installation")} />
          <Button size="sm" variant="outline" onClick={() => void cancelTranslationInstall().catch(e => toast.error(String(e)))}>
            {t("Cancel")}
          </Button>
        </div> : <div className="flex flex-wrap gap-2">
          {!ready && <Button size="sm" disabled={locked || !settings.eligible}
            onClick={() => void run("install", () => downloadTranslation(setProgress))}>
            {settings.partial_bytes > 0 ? t("Resume download") : settings.status === "repair" ? t("Download to repair") : t("Download and enable")}
          </Button>}
          {(ready || settings.status === "repair" || settings.partial_bytes > 0) && <Button size="sm" variant="outline" disabled={locked}
            onClick={() => void run("change", removeTranslation)}>
            {t("Remove translation model")}
          </Button>}
        </div>}
      </>}
    </section>
  );
}
