import { t } from "@/i18n";
import { useI18n, usePreferences } from "@/contexts/PreferencesContext";
import { toast } from "sonner";
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  AudioLines, Bell, ChevronRight, ClipboardPaste, FileUp, Gauge, Headset, History, Library, Mic, Stethoscope, Volume2, Archive,
  BookOpen, Braces, Cpu, Eye, Keyboard, Languages, Link2, ListChecks, ListFilter, Parentheses, Server, Smile, Waves,
  type LucideIcon,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Switch } from "@/components/ui/switch";
import { getTipsState, setTipsEnabled } from "@/lib/tips";
import { TOURS, tourLink, type Tour, type TourId } from "@/lib/tours";

/** Topics grouped like the app: dictation, text to speech, general. */
const GROUPS: { title: "dictation" | "Text to speech" | "General"; ids: TourId[] }[] = [
  { title: "dictation", ids: ["dictate", "speed", "gigaam_onnx", "dictation_translation", "microphone", "insert_mode", "history", "fillers", "ctrl_win", "lan_server", "lan_connect", "server_model", "saved_model_check"] },
  { title: "Text to speech", ids: ["synthesize", "voice", "tts_engine", "reading_style", "strip_brackets", "pronunciation", "speech_preview", "ai_normalization", "library", "tts_off"] },
  { title: "General", ids: ["backup", "updates", "diagnostics"] },
];

const ICONS: Record<TourId, LucideIcon> = {
  dictate: Mic, speed: Gauge, gigaam_onnx: Cpu, microphone: Headset, insert_mode: ClipboardPaste, history: History,
  dictation_translation: Languages,
  fillers: Waves, ctrl_win: Keyboard, lan_server: Server, lan_connect: Link2, server_model: ListFilter, saved_model_check: ListChecks,
  tts_engine: Cpu, reading_style: Smile, strip_brackets: Parentheses, pronunciation: BookOpen, speech_preview: Eye, ai_normalization: Braces,
  synthesize: FileUp, voice: Volume2, library: Library, tts_off: AudioLines, backup: Archive,
  updates: Bell, diagnostics: Stethoscope,
};

/** «Help»: short steps per task; «Show» opens the screen and highlights the real element. */
export function Help() {
  useI18n();
  const navigate = useNavigate();
  const { preferences } = usePreferences();
  const [tips, setTips] = useState<boolean | null>(null);
  const [savingTips, setSavingTips] = useState(false);
  const ttsEnabled = preferences?.tts_enabled ?? true;

  useEffect(() => {
    let active = true;
    getTipsState().then(state => {
      if (active) setTips(!state.disabled);
    }).catch(() => {
      if (active) toast.error(t("helpTipsLoadError"));
    });
    return () => { active = false; };
  }, []);

  async function toggleTips(enabled: boolean) {
    setSavingTips(true);
    try {
      const state = await setTipsEnabled(enabled);
      setTips(!state.disabled);
    } catch {
      toast.error(t("saveError"));
    } finally {
      setSavingTips(false);
    }
  }

  return <div className="space-y-6">
    <div>
      <h2 className="text-2xl font-semibold tracking-tight">{t("helpTitle")}</h2>
      <p className="mt-1 text-sm text-muted-foreground">{t("helpIntro")}</p>
    </div>
    <Card className="py-0">
      <CardContent className="flex items-center justify-between gap-3 py-4">
        <div className="space-y-0.5">
          <label htmlFor="help-tips" className="text-sm font-medium">{t("helpTipsSwitch")}</label>
          <p className="text-xs text-muted-foreground">{t("helpTipsNote")}</p>
        </div>
        <Switch id="help-tips" checked={tips ?? false} disabled={tips === null || savingTips} onCheckedChange={toggleTips} />
      </CardContent>
    </Card>
    {GROUPS.map(group => <section key={group.title} className="space-y-2">
      <h3 className="text-sm font-semibold text-muted-foreground">{t(group.title)}</h3>
      <Card className="py-0">
        <CardContent className="divide-y p-0">
          {group.ids.map(id => TOURS.find(tour => tour.id === id)).filter((tour): tour is Tour => !!tour).map(tour => {
            const Icon = ICONS[tour.id];
            const steps = t(tour.steps).split("\n").filter(Boolean);
            const link = tourLink(tour, ttsEnabled);
            return <details key={tour.id} className="group">
              <summary className="flex cursor-pointer list-none items-center gap-3 px-4 py-3 [&::-webkit-details-marker]:hidden">
                <ChevronRight className="h-4 w-4 shrink-0 text-muted-foreground transition-transform group-open:rotate-90" aria-hidden />
                <Icon className="h-4 w-4 shrink-0" aria-hidden />
                <span className="flex-1 text-sm font-medium">{t(tour.title)}</span>
                <Button variant="outline" size="sm" onClick={event => { event.preventDefault(); navigate(link.route, { state: link.state }); }}>{t("helpShow")}</Button>
              </summary>
              <ol className="list-decimal space-y-1 pr-4 pb-4 pl-16 text-sm leading-snug">
                {steps.map(step => <li key={step}>{step}</li>)}
              </ol>
              <p className="pr-4 pb-4 pl-16 text-sm text-muted-foreground">{t(tour.tip)}</p>
            </details>;
          })}
        </CardContent>
      </Card>
    </section>)}
  </div>;
}
