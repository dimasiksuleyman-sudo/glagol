import { t } from "@/i18n";
import { useI18n, usePreferences } from "@/contexts/PreferencesContext";
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";
import { Lightbulb } from "lucide-react";

import { Button } from "@/components/ui/button";
import { dismissTip, presentTip } from "@/lib/tips";
import { getTour, tourLink, type TourId } from "@/lib/tours";
import {
  getDictationSettings, getRecognitionsMinutes, getSpeechSettings, getUpdateSettings,
  listDocuments, localEngineState, localModelsStatus,
} from "@/lib/tauri";

/**
 * «Did you know?» card. Stays until closed — no timers: one tip a week during
 * the first month, then once a month, only about features not used yet.
 */
export function TipCard({ opening }: { opening: string }) {
  useI18n();
  const navigate = useNavigate();
  const { preferences } = usePreferences();
  const [tipId, setTipId] = useState<TourId | null>(null);
  const [dontShowAgain, setDontShowAgain] = useState(false);
  const [saving, setSaving] = useState(false);
  const ttsEnabled = preferences?.tts_enabled ?? true;

  // One opening can include several routes or StrictMode mounts.
  useEffect(() => {
    let disposed = false;
    void (async () => {
      try {
        const [dictation, minutes, updates, speech, models, engine, documents] = await Promise.all([
          getDictationSettings(), getRecognitionsMinutes(), getUpdateSettings(), getSpeechSettings(),
          localModelsStatus(), localEngineState(), ttsEnabled ? listDocuments() : Promise.resolve([]),
        ]);
        const model = models.models.find(m => m.id === speech.profile.model);
        const recommendationPending = speech.active_mode === "local" && model?.provider === "gigaam"
          && (model.id !== engine.recommendation.model || engine.options.device !== engine.recommendation.device);
        if (disposed) return;
        const picked = await presentTip({
          ttsEnabled, historyEnabled: dictation.history_enabled, documents: documents.length, minutes,
          defaultMicrophone: !dictation.device, ctrlWinAvailable: dictation.ctrl_win_supported && !dictation.ctrl_win,
          recommendationPending, autoCheck: updates.autoCheck,
        }, opening);
        if (!disposed) setTipId(picked);
      } catch {
        // No tip when the facts cannot be read.
      }
    })();
    return () => { disposed = true; };
  }, [opening, ttsEnabled]);

  const tour = getTour(tipId);
  if (!tipId || !tour) return null;

  const close = async (showTour: boolean) => {
    setSaving(true);
    try {
      await dismissTip(tipId, dontShowAgain);
      setTipId(null);
      if (showTour) {
        const link = tourLink(tour, ttsEnabled);
        navigate(link.route, { state: link.state });
      }
    } catch {
      toast.error(t("saveError"));
    } finally {
      setSaving(false);
    }
  };

  return <div className="space-y-3 rounded-lg border border-amber-200 bg-amber-50 p-4 dark:border-amber-900 dark:bg-amber-950/40" role="note">
    <div className="flex gap-3">
      <Lightbulb className="h-5 w-5 shrink-0 text-amber-500" aria-hidden />
      <div>
        <p className="text-sm font-semibold">{t("helpTipTitle")}</p>
        <p className="mt-1 text-sm leading-snug">{t(tour.tip)}</p>
      </div>
    </div>
    <div className="flex flex-wrap items-center gap-2">
      <Button size="sm" disabled={saving} onClick={() => void close(true)}>{t("helpShow")}</Button>
      <Button size="sm" variant="outline" disabled={saving} onClick={() => void close(false)}>{t("helpGotIt")}</Button>
      <label className="ml-auto flex items-center gap-2 text-xs text-muted-foreground">
        <input type="checkbox" checked={dontShowAgain} disabled={saving} onChange={e => setDontShowAgain(e.target.checked)} className="h-4 w-4" />
        {t("helpDontShowTips")}
      </label>
    </div>
  </div>;
}
