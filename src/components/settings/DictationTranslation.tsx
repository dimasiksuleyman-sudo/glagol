import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { currentLocale, t } from "@/i18n";
import {
  cancelTranslationImport, getTranslationSettings, importTranslation, removeTranslation,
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
  const [operation, setOperation] = useState<"import" | "change" | null>(null);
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

  const importing = operation === "import" || settings?.status === "installing";
  useEffect(() => {
    // After revisiting the page the original IPC progress channel may be gone.
    if (settings?.status !== "installing" || operation) return;
    const timer = setTimeout(() => { void refresh(); }, 750);
    return () => clearTimeout(timer);
  }, [settings, operation, refresh]);

  async function run(kind: "import" | "change", action: () => Promise<void>) {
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
  const locked = disabled || operation !== null || importing || loadError;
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
          {t("Tencent Hy-MT3 1.8B · Apache 2.0 · {p0} for the model, plus the worker", { p0: size(settings.model_bytes) })}
        </p>
        {!settings.eligible && <p className="text-sm">{t("Select local recognition and Russian to use translation.")}</p>}
        {settings.status === "missing" && <p className="text-sm">
          {t("Choose a folder containing the model files and glagol-hy-mt3-worker.exe.")}
        </p>}
        {settings.status === "repair" && <p role="alert" className="text-sm text-destructive">
          {t("Translation files need repair. Import the package again.")}
        </p>}
        {ready && <p className="text-sm">{t("Translation model ready")}</p>}
        {importing ? <div role="status" className="space-y-2">
          <p className="text-sm">{progress
            ? t("Imported {p0} of {p1}", { p0: size(progress.copied), p1: size(progress.total) })
            : t("Importing translation files…")}</p>
          <progress className="h-2 w-full accent-primary" value={progress?.copied}
            max={progress?.total} aria-label={t("Translation import")} />
          <Button size="sm" variant="outline" onClick={() => void cancelTranslationImport().catch(e => toast.error(String(e)))}>
            {t("Cancel import")}
          </Button>
        </div> : <div className="flex flex-wrap gap-2">
          {!ready && <Button size="sm" disabled={locked || !settings.eligible}
            onClick={() => void run("import", () => importTranslation(setProgress))}>
            {settings.status === "repair" ? t("Import to repair") : t("Import and enable")}
          </Button>}
          {(ready || settings.status === "repair") && <Button size="sm" variant="outline" disabled={locked}
            onClick={() => void run("change", removeTranslation)}>
            {t("Remove translation model")}
          </Button>}
        </div>}
      </>}
    </section>
  );
}
