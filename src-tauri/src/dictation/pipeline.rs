//! The dictation pipeline — the first user-facing feature of the marathon
//! (Sprint 6 PR3).
//!
//! [`run_dictation`] is the single async flow that stitches the two invisible
//! foundations together: it drives the recorder (PR2) from `Start` to a
//! finalized [`PcmAudio`], filters out silence and accidental taps (D8), sends
//! the clip to the STT provider (PR1), and delivers the recognised text into the
//! active window (PR4). Every side effect happens behind a **seam** so the whole
//! pipeline is exercised without a microphone, a network, a real clipboard, a
//! real keyboard, or a Tauri runtime:
//!
//! - [`RecorderControl`] — start/stop the capture (real impl: [`RecorderHandle`];
//!   a fake returns a canned [`PcmAudio`]).
//! - [`crate::stt::SttProvider`] — transcription (real: `OpenAiCompatStt`; a
//!   `FakeStt` returns canned text or errors).
//! - [`TextInserter`] + [`ClipboardAccess`] — the two delivery seams (PR4, D8):
//!   keystroke synthesis (real: `insert::SystemInserter`) and clipboard get/set
//!   (real: `insert::ArboardClipboard`), both blocking, both run inside one
//!   `spawn_blocking`. `FakeInserter`/`FakeClipboard` keep the headless CI box
//!   hardware-free (D9).
//! - [`DictationEmitter`] — the `dictation-state` event stream that drives the
//!   overlay pill (real: `AppHandle` in `lib.rs`; a `FakeEmitter` collects the
//!   states).
//!
//! # Watchdog (D10)
//!
//! The 60 s cap lives here as a **wall-clock** timer, not only in the recorder.
//! The recorder's sample-count cap (PR2 D9) auto-finalizes the buffer, but it
//! only hands the clip over in response to a `Stop`; if the hotkey's `Released`
//! is ever lost, that `Stop` would never arrive and the phase would wedge in
//! `Recording` forever. So the pipeline's own `select!` between the release
//! signal and a `sleep(watchdog)` guarantees a `Stop` is always sent. Whichever
//! branch wins, `recorder.stop()` returns the (possibly `truncated`) clip and
//! the flow continues. `truncated` rides all the way to the `done` event so the
//! user sees "обрезано по 60 с" rather than a silent truncation.

use std::time::{Duration, Instant};
use std::{future::Future, pin::Pin, sync::Mutex};

use tokio::sync::oneshot;

use super::insert::{
    insert_transcript, ClipboardAccess, InsertOutcome, InsertionMode, TextInserter,
};
use super::{DictationPhase, PcmAudio, RecorderError, RecorderHandle, StartedInfo};
use crate::commands::dictation::{recorder_error_to_user_facing_ru, stt_error_to_user_facing_ru};
use crate::stt::{wav, SttProvider};
use crate::translation::{self, Translation};

const TRANSLATION_TIMEOUT: Duration = Duration::from_secs(60);
const TRANSLATION_FAILED: &str = "Translation failed. Check the model or turn off translation.";

/// Broadcast event name carrying the dictation state-machine transitions (D7).
/// Kept in lock-step with `DICTATION_STATE_EVENT` in `src/lib/tauri.ts`.
/// kebab-case per project convention (`dictation-level`, `synthesis-completed`).
pub const DICTATION_STATE_EVENT: &str = "dictation-state";

/// A recording shorter than this is treated as an accidental tap and discarded
/// without touching the network (D8): a stray brush of the hotkey must not burn
/// an API request.
pub const MIN_DICTATION_MS: u32 = 300;

/// Linear-RMS silence threshold for a whole clip (D8). A clip quieter than this
/// is discarded as silence. Day-10 calibration (7 real clips) vindicated `0.005`
/// on 3 of 3 signal classes: measured room floor with a fan running was 0.00396
/// (−48 dBFS, correctly rejected), whisper 0.0105 (+8.5 dB, kept), normal speech
/// 0.0164 (+12.4 dB, kept). The threshold is **not moved** — it is correct, and
/// with ~a day of data it is too early to re-centre by distribution (that is
/// post-MVP). It lives inside the [`SILENCE_RMS_FLOOR`]..=[`SILENCE_RMS_CEILING`]
/// band; the `silence_threshold_sits_inside_calibration_band` test proves it.
pub const SILENCE_RMS_THRESHOLD: f32 = 0.005;

/// Measured room noise floor from day-10 calibration: a fan running during the
/// "silence" recording read 0.00396 linear RMS (−48 dBFS). Any silence threshold
/// at or below this lets ambient hum pass the gate, and Whisper then hallucinates
/// grammatical text nobody spoke straight into the clipboard. This is the hard
/// lower bound the [`relaxed_silence_threshold`] clamp must never cross.
pub const MEASURED_NOISE_FLOOR: f32 = 0.003_96;

/// Safety margin above [`MEASURED_NOISE_FLOOR`] for the threshold floor, so a
/// slightly noisier-than-measured room still can't push silence through.
pub const NOISE_FLOOR_MARGIN: f32 = 0.000_5;

/// Lower bound for any silence threshold (D10): the measured room floor plus a
/// margin. The original D8-b relaxation rider — "if whispers get cut, halve the
/// threshold" — is a self-destruct instruction: 0.005 ÷ 2 = 0.0025, *below* the
/// 0.00396 floor, so silence would pass always. The corrected criterion clamps to
/// this floor instead (see [`relaxed_silence_threshold`]).
pub const SILENCE_RMS_FLOOR: f32 = MEASURED_NOISE_FLOOR + NOISE_FLOOR_MARGIN;

/// Upper bound for any silence threshold (D10): **0.007**, safely below whisper's
/// measured 0.0105 RMS. Day-10 data refuted the original 0.01 ceiling, which sat
/// at ~95 % of whisper's RMS — a cliff that would cut real whispered speech, not
/// a fuse. No threshold (or future adaptive raise for noisy rooms) may exceed it.
pub const SILENCE_RMS_CEILING: f32 = 0.007;

/// Relax (lower) the silence threshold toward catching quieter speech, clamped so
/// it never drops to or below [`SILENCE_RMS_FLOOR`] (D10). This replaces the naive
/// "halve it" rider, which lands at 0.0025 — under the room floor — and would let
/// every clip (including pure silence) through. Pure and side-effect-free; the
/// adaptive/relaxation path that would call it is post-MVP, but the corrected,
/// floor-guarded criterion ships and is tested now so it can never regress to the
/// self-destruct form.
pub fn relaxed_silence_threshold(current: f32) -> f32 {
    (current * 0.5).max(SILENCE_RMS_FLOOR)
}

/// Default wall-clock watchdog: the same 60 s as the recorder's sample cap
/// ([`super::MAX_RECORDING_MS`]). Injectable via [`DictationOpts`] so tests can
/// drive the watchdog branch in milliseconds.
pub const DEFAULT_WATCHDOG: Duration = Duration::from_millis(super::MAX_RECORDING_MS as u64);

// ── Event contract (D7) ─────────────────────────────────────────────────

/// How the recognised text was delivered (D7/D13). `disposition` was reserved in
/// PR2's event design specifically so PR4 (auto-paste) could add `Pasted` without
/// breaking the wire contract. `Discarded` covers "nothing to deliver" — an
/// accidental tap, a silent clip, or an empty transcript — so the overlay can
/// hide the pill immediately with no "Скопировано" flash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Disposition {
    /// Paste events were sent to the active window (PR4). Serialises to `"pasted"`
    /// — the overlay shows «Вставлено». Means *sent to the OS*, not *landed in the
    /// app* (D11); the two cannot be distinguished by design of Windows.
    Pasted,
    /// Text written to the OS clipboard only — clipboard-only mode, or the paste
    /// keystroke failed and the transcript was left for a manual Ctrl+V.
    Clipboard,
    /// Nothing delivered — the clip was filtered or the transcript was empty.
    Discarded,
}

/// The dictation state machine as broadcast to the overlay (D7).
///
/// `#[serde(tag = "kind", rename_all = "camelCase")]` matches the discriminated
/// union in `src/lib/tauri.ts`, so the overlay narrows with `switch (e.kind)`.
/// The `done` variant carries `truncated` (D10) so a 60 s-capped recording
/// surfaces "обрезано по 60 с" instead of truncating silently.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DictationState {
    /// Device is opening; no signal to speak until the first audio packet.
    Starting,
    /// Capturing — the pill shows live RMS bars (fed by `dictation-level`).
    Recording,
    /// Recording stopped, transcription in flight — the pill shows «Распознаю…».
    Processing,
    /// Recognition is complete and the final text is being translated.
    Translating,
    /// Terminal success/silent-discard. `disposition` says what happened;
    /// `truncated` is `true` only when the 60 s cap forced finalization.
    Done {
        disposition: Disposition,
        truncated: bool,
    },
    /// Terminal failure. `message` is a ready-to-display Russian sentence.
    Error { message: String },
}

/// A sink for [`DictationState`] transitions (D7).
///
/// The real implementation (for `tauri::AppHandle`, in `lib.rs`) emits the
/// `dictation-state` event; a `FakeEmitter` collects the states in tests.
/// `Clone + Send + 'static` because the pipeline runs on a spawned task.
pub trait DictationEmitter: Clone + Send + 'static {
    /// Broadcast one state transition to the overlay.
    fn emit_state(&self, state: DictationState);
}

/// Start/stop the microphone capture (the recorder seam for the pipeline).
///
/// [`RecorderHandle`] is the real implementation — it forwards to the dedicated
/// recorder thread (PR2). A `FakeRecorder` in tests returns a canned
/// [`PcmAudio`] so the pipeline's control flow is deterministic without a
/// capture thread or hardware.
#[allow(async_fn_in_trait)]
pub trait RecorderControl {
    /// Open the device and wait until the first audio packet has been retained.
    async fn start(&self, device: Option<String>) -> Result<StartedInfo, RecorderError>;
    /// Stop capture and return the finalized 16 kHz mono clip.
    async fn stop(&self) -> Result<PcmAudio, RecorderError>;
}

impl RecorderControl for RecorderHandle {
    async fn start(&self, device: Option<String>) -> Result<StartedInfo, RecorderError> {
        RecorderHandle::start(self, device).await
    }
    async fn stop(&self) -> Result<PcmAudio, RecorderError> {
        RecorderHandle::stop(self).await
    }
}

// ── Pipeline inputs / outputs ───────────────────────────────────────────

/// Why a recording produced nothing to deliver (D8). Carried by
/// [`DictationOutcome::Discarded`] for logging/assertions; the user just sees
/// the pill disappear (a `done` event with [`Disposition::Discarded`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscardReason {
    /// Hotkey released before the microphone delivered its first packet.
    ReleasedDuringStartup,
    /// Shorter than [`MIN_DICTATION_MS`] — an accidental tap.
    TooShort,
    /// Whole-clip RMS below [`SILENCE_RMS_THRESHOLD`] — silence.
    Silent,
    /// The provider returned empty/whitespace-only text.
    EmptyTranscript,
    /// The trigger cancelled the recording: Ctrl+Win was part of another
    /// Windows shortcut ([`StopSignal::Cancel`]).
    Cancelled,
}

/// Why the hotkey side ended a recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopSignal {
    /// The shortcut was released: stop, recognize and deliver.
    Release,
    /// The chord turned out to be another shortcut: stop and discard without
    /// recognition or insertion.
    Cancel,
}

/// What [`run_dictation`] did, for the caller's follow-up (tray icon reset,
/// advisory usage accounting) and for tests. Not sent over IPC — the user-facing
/// signal is the [`DictationState`] event stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictationOutcome {
    /// Text delivered. `duration_ms` feeds the advisory recognition-seconds
    /// counter (D13); `text` + `disposition` feed the opt-in history write
    /// (Sprint 6 PR5a, D2/D4) — the caller maps `disposition` to the persisted
    /// `dictations.status` (`pasted` | `clipboard`).
    Delivered {
        truncated: bool,
        duration_ms: u32,
        text: String,
        disposition: Disposition,
    },
    /// Nothing delivered — filtered clip or empty transcript. Never written to
    /// history (D2: `discarded` has no transcript to record).
    Discarded(DiscardReason),
    /// An error was surfaced. If translation failed after recognition, retain
    /// the audio duration for usage accounting without retaining the source text.
    Failed {
        message: String,
        recognized_duration_ms: Option<u32>,
    },
}

/// Per-run knobs. `device`/`lang`/`mode` come from persisted STT settings;
/// `watchdog` defaults to [`DEFAULT_WATCHDOG`] and is overridden only by tests.
pub struct DictationOpts {
    pub device: Option<String>,
    pub lang: Option<String>,
    /// How to deliver the transcript (D12). Read from `stt_insertion_mode`.
    pub mode: InsertionMode,
    pub watchdog: Duration,
    /// Drop hesitation sounds («эм», «э-э», "um") before delivery
    /// ([`crate::dictation::fillers`]). Read from `dictation_remove_fillers`.
    pub remove_fillers: bool,
}

impl DictationOpts {
    /// Production options: no explicit device (system default), the given
    /// language + insertion mode, the full 60 s watchdog.
    pub fn new(device: Option<String>, lang: Option<String>, mode: InsertionMode) -> Self {
        Self {
            device,
            lang,
            mode,
            watchdog: DEFAULT_WATCHDOG,
            remove_fillers: false,
        }
    }

    /// The same options with hesitation-sound removal switched on or off.
    pub fn with_remove_fillers(mut self, remove_fillers: bool) -> Self {
        self.remove_fillers = remove_fillers;
        self
    }
}

/// Optional post-recognition translator for the session.
pub trait DictationTranslator: Sync {
    fn translate<'a>(
        &'a self,
        text: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<String, translation::Error>> + Send + 'a>>;
}

impl DictationTranslator for Translation {
    fn translate<'a>(
        &'a self,
        text: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<String, translation::Error>> + Send + 'a>> {
        Box::pin(Translation::translate(self, text))
    }
}

/// The borrowed dependencies [`run_dictation`] drives. Bundled into a struct so
/// the function signature stays readable as the seam count grows.
pub struct DictationDeps<'a, R, P, I, C, E>
where
    R: RecorderControl,
    P: SttProvider,
    I: TextInserter,
    C: ClipboardAccess,
    E: DictationEmitter,
{
    pub recorder: &'a R,
    pub provider: &'a P,
    pub translator: Option<&'a dyn DictationTranslator>,
    /// Keystroke synthesis seam (D8). Real impl: `insert::SystemInserter`.
    pub inserter: &'a I,
    /// Clipboard get/set seam (D8). Real impl: `insert::ArboardClipboard`.
    pub clipboard: &'a C,
    pub emitter: &'a E,
    /// App-level phase (D13). Set to `Recording` for the capture, `Processing`
    /// during transcription, `Idle` on every exit. `std::sync::Mutex`, only ever
    /// locked in a block scope — never held across an `.await`.
    pub phase: &'a Mutex<DictationPhase>,
}

// ── Pure helpers ────────────────────────────────────────────────────────

/// Linear RMS of a finalized clip, computed on the `i16` samples reinterpreted
/// as `f32` in `[-1, 1)`. Uses [`super::rms_iter`] over a lazy map so the level
/// meter and the silence filter measure loudness identically **without** first
/// allocating a parallel `Vec<f32>` (the PR4 `rms_iter` carry-over — ~3.84 MB
/// saved on a 60 s clip).
fn clip_rms(pcm: &PcmAudio) -> f32 {
    super::rms_iter(pcm.samples.iter().map(|&s| s as f32 / 32768.0))
}

/// Decide whether a finalized clip should be discarded before spending an API
/// call (D8). `rms` is passed in (already computed + logged by the caller) so
/// the debug log fires for *every* clip, discarded or not.
fn discard_reason(duration_ms: u32, rms: f32) -> Option<DiscardReason> {
    if duration_ms < MIN_DICTATION_MS {
        return Some(DiscardReason::TooShort);
    }
    if rms < SILENCE_RMS_THRESHOLD {
        return Some(DiscardReason::Silent);
    }
    None
}

/// Set the shared phase in a tight block scope (never held across an `.await`).
fn set_phase(phase: &Mutex<DictationPhase>, next: DictationPhase) {
    if let Ok(mut guard) = phase.lock() {
        *guard = next;
    }
}

// ── The pipeline ────────────────────────────────────────────────────────

/// Run one dictation from `Start` to delivery (D13).
///
/// Sequence: emit `starting` → await first audio → emit `recording` → wait for `Released` *or*
/// the watchdog → stop the recorder → silence filter (D8) → emit `processing`
/// → transcribe (PR1) → insert the text into the active window behind the
/// [`TextInserter`] + [`ClipboardAccess`] seams (D6) → emit the terminal
/// `done`/`error`. Every failure surfaces as an
/// `error` event with a Russian sentence and returns [`DictationOutcome::Failed`];
/// the phase is reset to `Idle` on every exit.
///
/// `released` resolves when the hotkey is released (the sender is stored by the
/// `Pressed` handler and fired by `Released`); a dropped sender (app shutdown)
/// resolves it too, which simply stops the recording — the correct behaviour.
/// [`StopSignal::Cancel`] stops and discards without recognition.
pub async fn run_dictation<R, P, I, C, E>(
    deps: DictationDeps<'_, R, P, I, C, E>,
    opts: DictationOpts,
    mut released: oneshot::Receiver<StopSignal>,
) -> DictationOutcome
where
    R: RecorderControl,
    P: SttProvider,
    I: TextInserter,
    C: ClipboardAccess,
    E: DictationEmitter,
{
    set_phase(deps.phase, DictationPhase::Recording);
    deps.emitter.emit_state(DictationState::Starting);

    // Start capture. A start failure (no mic, permission denied) is the first
    // thing the user can hit — surface it in the pill (test #9). A successful
    // start that fell back to the system default (the pinned device is gone,
    // D6) is a warning, never an error — dictation proceeds on the default mic.
    let started = tokio::select! {
        // If both are already ready, complete the successful start and stop
        // normally below. While the device is still opening, release cancels.
        biased;
        result = deps.recorder.start(opts.device) => result,
        _ = &mut released => {
            // Stop is queued behind Start on the recorder thread. Await cleanup
            // before allowing another session; never submit an unready clip.
            let _ = deps.recorder.stop().await;
            return discard(&deps, DiscardReason::ReleasedDuringStartup);
        }
    };
    match started {
        Ok(info) => {
            if info.fell_back_to_default {
                tracing::warn!(
                    device = %info.device_name,
                    "pinned dictation device unavailable — falling back to system default"
                );
            }
        }
        Err(e) => return fail(&deps, recorder_error_to_user_facing_ru(&e), None),
    }
    deps.emitter.emit_state(DictationState::Recording);

    // Wait for the hotkey release or the watchdog, whichever comes first (D10).
    tokio::select! {
        signal = released => {
            if signal == Ok(StopSignal::Cancel) {
                let _ = deps.recorder.stop().await;
                tracing::debug!("dictation cancelled by another key; clip dropped");
                return discard(&deps, DiscardReason::Cancelled);
            }
        }
        _ = tokio::time::sleep(opts.watchdog) => {
            tracing::debug!("dictation watchdog fired after {:?}; sending Stop", opts.watchdog);
        }
    }

    // Stop + finalize. Either branch above converges here. Latency is measured
    // from here: it is what the user waits for after releasing the shortcut.
    let released_at = Instant::now();
    let diagnostic_model = deps.provider.diagnostic_model();
    let pcm = match deps.recorder.stop().await {
        Ok(pcm) => pcm,
        Err(e) => return fail(&deps, recorder_error_to_user_facing_ru(&e), None),
    };

    // Silence filter (D8). Compute + log RMS for every clip (D8-a), then decide.
    let rms = clip_rms(&pcm);
    tracing::debug!(
        duration_ms = pcm.duration_ms,
        rms,
        truncated = pcm.truncated,
        "dictation clip finalized"
    );
    if let Some(reason) = discard_reason(pcm.duration_ms, rms) {
        tracing::debug!(?reason, "dictation clip discarded before transcription");
        if let Some(model) = diagnostic_model {
            tracing::info!(
                model,
                ?reason,
                duration_ms = pcm.duration_ms,
                "local dictation discarded"
            );
        }
        return discard(&deps, reason);
    }

    // Transcribe (PR1). The clip is already 16 kHz mono S16LE; wrap it as WAV.
    set_phase(deps.phase, DictationPhase::Processing);
    deps.emitter.emit_state(DictationState::Processing);
    let stop_ms = released_at.elapsed().as_millis() as u64;
    let wav_bytes = wav::wrap_wav_s16le_mono(&pcm.samples, pcm.sample_rate);
    let stt_started = Instant::now();
    let text = match deps
        .provider
        .transcribe(wav_bytes, opts.lang.as_deref())
        .await
    {
        Ok(t) => t.text,
        Err(e) => {
            if let Some(model) = diagnostic_model {
                tracing::warn!(
                    model,
                    duration_ms = pcm.duration_ms,
                    stt_ms = stt_started.elapsed().as_millis() as u64,
                    "local dictation recognition failed"
                );
            }
            tracing::debug!(
                stop_ms,
                stt_ms = stt_started.elapsed().as_millis() as u64,
                "dictation recognition failed"
            );
            return fail(&deps, stt_error_to_user_facing_ru(&e), None);
        }
    };
    let stt_ms = stt_started.elapsed().as_millis() as u64;

    // A provider can return empty text for a clip that passed the RMS gate
    // (breath, a click). Nothing to deliver — discard silently rather than
    // stamping an empty clipboard.
    // Hesitation sounds («эм-м», "um") go before the emptiness check, so a
    // dictation of sounds only inserts nothing.
    let cleaned;
    let text = if opts.remove_fillers {
        cleaned = super::fillers::remove_fillers(&text);
        cleaned.as_str()
    } else {
        text.trim()
    };
    if text.is_empty() {
        tracing::debug!("provider returned empty transcript; discarding");
        if let Some(model) = diagnostic_model {
            tracing::info!(model, reason = ?DiscardReason::EmptyTranscript, duration_ms = pcm.duration_ms, "local dictation discarded");
        }
        return discard(&deps, DiscardReason::EmptyTranscript);
    }

    let (text, translation_ms) = if let Some(translator) = deps.translator {
        deps.emitter.emit_state(DictationState::Translating);
        let started = Instant::now();
        let result = tokio::time::timeout(TRANSLATION_TIMEOUT, translator.translate(text))
            .await
            .unwrap_or(Err(translation::Error::Timeout));
        let elapsed_ms = started.elapsed().as_millis() as u64;
        match result {
            Ok(translated) if !translated.trim().is_empty() => {
                (translated.trim().to_owned(), Some(elapsed_ms))
            }
            result => {
                tracing::warn!(
                    model = translation::MODEL_ID,
                    translation_ms = elapsed_ms,
                    stt_ms,
                    release_to_text_ms = released_at.elapsed().as_millis() as u64,
                    error = ?result.err().unwrap_or(translation::Error::Inference),
                    "local dictation translation failed"
                );
                return fail(&deps, TRANSLATION_FAILED.into(), Some(pcm.duration_ms));
            }
        }
    } else {
        (text.to_owned(), None)
    };

    // Deliver: snapshot → clipboard → paste → restore, all behind the seams and
    // off the async worker (D6/D9). `enigo` + `arboard` are both blocking, so the
    // whole insertion runs in one `spawn_blocking`; the seams are cheap `Clone`s
    // that construct their real OS handle per call (D8).
    let inserter = deps.inserter.clone();
    let clipboard = deps.clipboard.clone();
    let owned = text.clone();
    let mode = opts.mode;
    let insert_started = Instant::now();
    let delivery =
        tokio::task::spawn_blocking(move || insert_transcript(&inserter, &clipboard, &owned, mode))
            .await;

    if let Some(model) = diagnostic_model {
        tracing::info!(
            model,
            duration_ms = pcm.duration_ms,
            stt_ms,
            translation_ms,
            translation_model = translation_ms.map(|_| translation::MODEL_ID),
            insert_ms = insert_started.elapsed().as_millis() as u64,
            release_to_text_ms = released_at.elapsed().as_millis() as u64,
            outcome = ?delivery.as_ref().ok(),
            "local dictation result"
        );
    }
    tracing::debug!(
        duration_ms = pcm.duration_ms,
        stop_ms,
        stt_ms,
        translation_ms,
        insert_ms = insert_started.elapsed().as_millis() as u64,
        release_to_text_ms = released_at.elapsed().as_millis() as u64,
        "dictation latency"
    );
    match delivery {
        Ok(insert_outcome) => {
            let disposition = match insert_outcome {
                InsertOutcome::Pasted => Disposition::Pasted,
                InsertOutcome::ClipboardOnly => Disposition::Clipboard,
                // We couldn't even write the clipboard (busy) — nothing was
                // delivered anywhere, so tell the user loudly (D10).
                InsertOutcome::Failed => {
                    return fail(
                        &deps,
                        "Буфер обмена занят другим приложением. Попробуйте ещё раз.".to_string(),
                        None,
                    );
                }
            };
            deps.emitter.emit_state(DictationState::Done {
                disposition,
                truncated: pcm.truncated,
            });
            set_phase(deps.phase, DictationPhase::Idle);
            DictationOutcome::Delivered {
                truncated: pcm.truncated,
                duration_ms: pcm.duration_ms,
                text,
                disposition,
            }
        }
        // spawn_blocking join failure (panic inside the blocking task).
        Err(e) => fail(&deps, format!("Не удалось выполнить вставку: {e}."), None),
    }
}

/// Emit an `error` event, reset the phase, and report failure.
fn fail<R, P, I, C, E>(
    deps: &DictationDeps<'_, R, P, I, C, E>,
    message: String,
    recognized_duration_ms: Option<u32>,
) -> DictationOutcome
where
    R: RecorderControl,
    P: SttProvider,
    I: TextInserter,
    C: ClipboardAccess,
    E: DictationEmitter,
{
    deps.emitter.emit_state(DictationState::Error {
        message: message.clone(),
    });
    set_phase(deps.phase, DictationPhase::Idle);
    DictationOutcome::Failed {
        message,
        recognized_duration_ms,
    }
}

/// Emit a silent-discard `done` event, reset the phase, and report the reason.
fn discard<R, P, I, C, E>(
    deps: &DictationDeps<'_, R, P, I, C, E>,
    reason: DiscardReason,
) -> DictationOutcome
where
    R: RecorderControl,
    P: SttProvider,
    I: TextInserter,
    C: ClipboardAccess,
    E: DictationEmitter,
{
    deps.emitter.emit_state(DictationState::Done {
        disposition: Disposition::Discarded,
        truncated: false,
    });
    set_phase(deps.phase, DictationPhase::Idle);
    DictationOutcome::Discarded(reason)
}

#[cfg(test)]
mod tests {
    use super::super::insert::fakes::{FakeClipboard, FakeInserter};
    use super::*;
    use std::sync::{Arc, Mutex};

    use crate::stt::{SttError, Transcript};

    // ── test doubles ──

    /// A recorder that returns canned start/stop results — no thread, no cpal.
    struct FakeRecorder {
        start: Result<StartedInfo, RecorderError>,
        stop: std::sync::Mutex<Option<Result<PcmAudio, RecorderError>>>,
    }

    impl FakeRecorder {
        fn ok(stop: Result<PcmAudio, RecorderError>) -> Self {
            Self {
                start: Ok(StartedInfo {
                    device_name: "fake".into(),
                    fell_back_to_default: false,
                }),
                stop: std::sync::Mutex::new(Some(stop)),
            }
        }
        fn start_fails(err: RecorderError) -> Self {
            Self {
                start: Err(err),
                stop: std::sync::Mutex::new(Some(Ok(PcmAudio::from_samples_16k(vec![], false)))),
            }
        }
        /// A recorder whose `start` succeeds but reports the pinned device was
        /// missing and it fell back to the system default (D6).
        fn ok_fell_back(stop: Result<PcmAudio, RecorderError>) -> Self {
            Self {
                start: Ok(StartedInfo {
                    device_name: "default".into(),
                    fell_back_to_default: true,
                }),
                stop: std::sync::Mutex::new(Some(stop)),
            }
        }
    }

    impl RecorderControl for FakeRecorder {
        async fn start(&self, _device: Option<String>) -> Result<StartedInfo, RecorderError> {
            self.start.clone()
        }
        async fn stop(&self) -> Result<PcmAudio, RecorderError> {
            self.stop.lock().unwrap().take().expect("stop called once")
        }
    }

    /// A provider returning a canned transcript or error.
    struct FakeStt {
        result: std::sync::Mutex<Option<Result<Transcript, SttError>>>,
        calls: Arc<std::sync::Mutex<u32>>,
    }

    impl FakeStt {
        fn text(s: &str) -> Self {
            Self {
                result: std::sync::Mutex::new(Some(Ok(Transcript { text: s.into() }))),
                calls: Arc::new(std::sync::Mutex::new(0)),
            }
        }
        fn err(e: SttError) -> Self {
            Self {
                result: std::sync::Mutex::new(Some(Err(e))),
                calls: Arc::new(std::sync::Mutex::new(0)),
            }
        }
    }

    impl SttProvider for FakeStt {
        async fn transcribe(
            &self,
            _wav: Vec<u8>,
            _lang: Option<&str>,
        ) -> Result<Transcript, SttError> {
            *self.calls.lock().unwrap() += 1;
            self.result.lock().unwrap().take().expect("transcribe once")
        }
        async fn list_models(&self) -> Result<Vec<String>, SttError> {
            Ok(vec![])
        }
    }

    #[derive(Clone, Default)]
    struct FakeEmitter {
        states: Arc<std::sync::Mutex<Vec<DictationState>>>,
    }

    impl FakeEmitter {
        fn states(&self) -> Vec<DictationState> {
            self.states.lock().unwrap().clone()
        }
    }

    impl DictationEmitter for FakeEmitter {
        fn emit_state(&self, state: DictationState) {
            self.states.lock().unwrap().push(state);
        }
    }

    /// A loud clip (`amp` per sample) of `duration_ms` at 16 kHz.
    fn loud_clip(duration_ms: u32, amp: i16, truncated: bool) -> PcmAudio {
        let n = (16_000u64 * duration_ms as u64 / 1000) as usize;
        PcmAudio::from_samples_16k(vec![amp; n], truncated)
    }

    enum TranslationReply {
        Text(&'static str),
        Fail,
        Late,
    }

    struct FakeTranslator {
        reply: TranslationReply,
        requests: Mutex<Vec<String>>,
    }

    impl FakeTranslator {
        fn new(reply: TranslationReply) -> Self {
            Self {
                reply,
                requests: Mutex::default(),
            }
        }
    }

    impl DictationTranslator for FakeTranslator {
        fn translate<'a>(
            &'a self,
            text: &'a str,
        ) -> Pin<Box<dyn Future<Output = Result<String, translation::Error>> + Send + 'a>> {
            Box::pin(async move {
                self.requests.lock().unwrap().push(text.to_owned());
                match self.reply {
                    TranslationReply::Text(text) => Ok(text.into()),
                    TranslationReply::Fail => Err(translation::Error::Worker),
                    TranslationReply::Late => {
                        tokio::time::sleep(TRANSLATION_TIMEOUT + Duration::from_secs(1)).await;
                        Ok("late text".into())
                    }
                }
            })
        }
    }

    async fn translated_run(
        source: &str,
        translator: &FakeTranslator,
        inserter: &FakeInserter,
        clipboard: &FakeClipboard,
        mode: InsertionMode,
    ) -> (DictationOutcome, Vec<DictationState>) {
        let (tx, rx) = oneshot::channel();
        tx.send(StopSignal::Release).unwrap();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);
        let outcome = run_dictation(
            DictationDeps {
                recorder: &FakeRecorder::ok(Ok(loud_clip(1500, 8000, false))),
                provider: &FakeStt::text(source),
                translator: Some(translator),
                inserter,
                clipboard,
                emitter: &emitter,
                phase: &phase,
            },
            DictationOpts::new(None, Some("ru".into()), mode).with_remove_fillers(true),
            rx,
        )
        .await;
        assert_eq!(*phase.lock().unwrap(), DictationPhase::Idle);
        (outcome, emitter.states())
    }

    #[tokio::test]
    async fn translation_routes_cleaned_text_and_delivers_to_app_once() {
        let translator = FakeTranslator::new(TranslationReply::Text(" English output "));
        let inserter = FakeInserter::own_window(true);
        let clipboard = FakeClipboard::with_text("prior clipboard");
        let (outcome, states) = translated_run(
            "Эм-м, давай завтра.",
            &translator,
            &inserter,
            &clipboard,
            InsertionMode::Paste,
        )
        .await;

        assert_eq!(*translator.requests.lock().unwrap(), ["Давай завтра."]);
        assert_eq!(inserter.calls(), ["insert_in_app"]);
        assert_eq!(inserter.in_app_texts(), ["English output"]);
        assert!(clipboard.writes().is_empty());
        assert_eq!(
            outcome,
            DictationOutcome::Delivered {
                truncated: false,
                duration_ms: 1500,
                text: "English output".into(),
                disposition: Disposition::Pasted,
            }
        );
        assert!(matches!(
            &states[2..],
            [
                DictationState::Processing,
                DictationState::Translating,
                DictationState::Done { .. }
            ]
        ));
    }

    #[tokio::test]
    async fn translation_respects_clipboard_mode_and_blocked_paste() {
        for mode in [InsertionMode::ClipboardOnly, InsertionMode::Paste] {
            let translator = FakeTranslator::new(TranslationReply::Text("English output"));
            let inserter = FakeInserter::blocked_preparation();
            let clipboard = FakeClipboard::with_text("prior clipboard");
            let (outcome, _) =
                translated_run("проверка", &translator, &inserter, &clipboard, mode).await;

            assert!(matches!(
                outcome,
                DictationOutcome::Delivered {
                    disposition: Disposition::Clipboard,
                    ..
                }
            ));
            assert_eq!(translator.requests.lock().unwrap().len(), 1);
            assert_eq!(clipboard.writes(), ["English output"]);
            assert_eq!(
                inserter.calls(),
                if mode == InsertionMode::Paste {
                    &["prepare_paste"][..]
                } else {
                    &[]
                }
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn translation_errors_and_late_reply_leave_delivery_untouched() {
        for reply in [
            TranslationReply::Fail,
            TranslationReply::Text(" "),
            TranslationReply::Late,
        ] {
            let translator = FakeTranslator::new(reply);
            let inserter = FakeInserter::default();
            let clipboard = FakeClipboard::with_text("prior clipboard");
            let (outcome, states) = translated_run(
                "проверка",
                &translator,
                &inserter,
                &clipboard,
                InsertionMode::Paste,
            )
            .await;
            assert!(matches!(
                outcome,
                DictationOutcome::Failed {
                    recognized_duration_ms: Some(1500),
                    ..
                }
            ));
            assert!(matches!(states.last(), Some(DictationState::Error { .. })));
            assert!(inserter.calls().is_empty());
            assert!(clipboard.writes().is_empty());
            assert_eq!(clipboard.content().as_deref(), Some("prior clipboard"));
        }
    }

    #[tokio::test]
    async fn translation_skips_transcript_emptied_by_filler_removal() {
        let translator = FakeTranslator::new(TranslationReply::Fail);
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::with_text("prior clipboard");
        let (outcome, states) = translated_run(
            "Э-э... хм.",
            &translator,
            &inserter,
            &clipboard,
            InsertionMode::Paste,
        )
        .await;
        assert_eq!(
            outcome,
            DictationOutcome::Discarded(DiscardReason::EmptyTranscript)
        );
        assert!(!states.contains(&DictationState::Translating));
        assert!(translator.requests.lock().unwrap().is_empty());
        assert!(inserter.calls().is_empty());
        assert!(clipboard.writes().is_empty());
    }

    /// Assemble deps + fired-release and run the pipeline to completion.
    ///
    /// Uses [`InsertionMode::ClipboardOnly`] so the plan is a single `SetText`
    /// (no synthetic keystrokes, no 300 ms settle) — the pipeline's control flow
    /// and the surviving-PR3 `Disposition::Clipboard` contract are what these
    /// tests exercise; the paste path itself is covered exhaustively in
    /// `insert.rs` and by the dedicated Paste-mode test below.
    async fn run(
        recorder: &FakeRecorder,
        provider: &FakeStt,
        inserter: &FakeInserter,
        clipboard: &FakeClipboard,
        emitter: &FakeEmitter,
        phase: &Mutex<DictationPhase>,
    ) -> DictationOutcome {
        let (tx, rx) = oneshot::channel();
        tx.send(StopSignal::Release).unwrap(); // release immediately — watchdog untouched
        run_dictation(
            DictationDeps {
                recorder,
                provider,
                translator: None,
                inserter,
                clipboard,
                emitter,
                phase,
            },
            DictationOpts {
                device: None,
                lang: Some("ru".into()),
                mode: InsertionMode::ClipboardOnly,
                watchdog: DEFAULT_WATCHDOG,
                remove_fillers: false,
            },
            rx,
        )
        .await
    }

    // ── happy path ──

    #[derive(Default)]
    struct DelayedRecorder {
        entered: tokio::sync::Notify,
        ready: tokio::sync::Notify,
        stopped: std::sync::atomic::AtomicBool,
    }

    impl RecorderControl for DelayedRecorder {
        async fn start(&self, _device: Option<String>) -> Result<StartedInfo, RecorderError> {
            self.entered.notify_one();
            self.ready.notified().await;
            Ok(StartedInfo {
                device_name: "delayed".into(),
                fell_back_to_default: false,
            })
        }

        async fn stop(&self) -> Result<PcmAudio, RecorderError> {
            self.stopped
                .store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(loud_clip(1000, 8000, false))
        }
    }

    #[tokio::test]
    async fn recording_signal_waits_for_recorder_readiness() {
        let recorder = DelayedRecorder::default();
        let provider = FakeStt::text("Первое слово");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);
        let (release, rx) = oneshot::channel();
        let task = run_dictation(
            DictationDeps {
                recorder: &recorder,
                provider: &provider,
                translator: None,
                inserter: &inserter,
                clipboard: &clipboard,
                emitter: &emitter,
                phase: &phase,
            },
            DictationOpts::new(None, None, InsertionMode::ClipboardOnly),
            rx,
        );
        tokio::pin!(task);
        tokio::select! {
            biased;
            _ = &mut task => panic!("must wait for microphone readiness"),
            _ = recorder.entered.notified() => {}
        }
        assert_eq!(
            emitter.states(),
            vec![DictationState::Starting],
            "no recording signal while the microphone is opening"
        );
        recorder.ready.notify_one();
        release.send(StopSignal::Release).unwrap();
        assert!(matches!(task.await, DictationOutcome::Delivered { .. }));
        assert_eq!(emitter.states()[1], DictationState::Recording);
        assert_eq!(clipboard.content().as_deref(), Some("Первое слово"));
    }

    #[tokio::test]
    async fn release_during_startup_stops_capture_without_recording_or_stt() {
        let recorder = DelayedRecorder::default();
        let provider = FakeStt::text("unused");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);
        let (release, rx) = oneshot::channel();
        let task = run_dictation(
            DictationDeps {
                recorder: &recorder,
                provider: &provider,
                translator: None,
                inserter: &inserter,
                clipboard: &clipboard,
                emitter: &emitter,
                phase: &phase,
            },
            DictationOpts::new(None, None, InsertionMode::ClipboardOnly),
            rx,
        );
        tokio::pin!(task);
        tokio::select! {
            biased;
            _ = &mut task => panic!("must wait for microphone readiness"),
            _ = recorder.entered.notified() => {}
        }
        release.send(StopSignal::Release).unwrap();
        let outcome = tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .expect("release must cancel a pending start");
        assert!(matches!(outcome, DictationOutcome::Discarded(_)));
        assert!(recorder.stopped.load(std::sync::atomic::Ordering::SeqCst));
        assert!(!emitter.states().contains(&DictationState::Recording));
        assert_eq!(*provider.calls.lock().unwrap(), 0);
        assert!(clipboard.writes().is_empty());
        assert_eq!(*phase.lock().unwrap(), DictationPhase::Idle);
    }

    #[tokio::test]
    async fn delivers_text_to_clipboard_on_success() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("Привет, мир");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;

        assert!(
            matches!(
                &outcome,
                DictationOutcome::Delivered {
                    truncated: false,
                    duration_ms: 1000,
                    text,
                    disposition: Disposition::Clipboard,
                } if text == "Привет, мир"
            ),
            "got: {outcome:?}"
        );
        assert_eq!(clipboard.content(), Some("Привет, мир".to_string()));
        assert_eq!(
            emitter.states(),
            vec![
                DictationState::Starting,
                DictationState::Recording,
                DictationState::Processing,
                DictationState::Done {
                    disposition: Disposition::Clipboard,
                    truncated: false
                },
            ]
        );
        assert_eq!(*phase.lock().unwrap(), DictationPhase::Idle);
    }

    #[tokio::test]
    async fn trims_transcript_before_delivery() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("  привет  \n");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert_eq!(clipboard.content(), Some("привет".to_string()));
    }

    /// Run with filler removal switched on.
    async fn run_removing_fillers(text: &str, clipboard: &FakeClipboard) -> DictationOutcome {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text(text);
        let (tx, rx) = oneshot::channel();
        tx.send(StopSignal::Release).unwrap();
        run_dictation(
            DictationDeps {
                recorder: &recorder,
                provider: &provider,
                translator: None,
                inserter: &FakeInserter::default(),
                clipboard,
                emitter: &FakeEmitter::default(),
                phase: &Mutex::new(DictationPhase::Idle),
            },
            DictationOpts::new(None, None, InsertionMode::ClipboardOnly).with_remove_fillers(true),
            rx,
        )
        .await
    }

    #[tokio::test]
    async fn cancel_stops_and_discards_without_recognition() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(2000, 8000, false)));
        let provider = FakeStt::text("не должно вставиться");
        let clipboard = FakeClipboard::empty();
        let (tx, rx) = oneshot::channel();
        tx.send(StopSignal::Cancel).unwrap();
        let outcome = run_dictation(
            DictationDeps {
                recorder: &recorder,
                provider: &provider,
                translator: None,
                inserter: &FakeInserter::default(),
                clipboard: &clipboard,
                emitter: &FakeEmitter::default(),
                phase: &Mutex::new(DictationPhase::Idle),
            },
            DictationOpts::new(None, None, InsertionMode::ClipboardOnly),
            rx,
        )
        .await;
        assert_eq!(
            outcome,
            DictationOutcome::Discarded(DiscardReason::Cancelled)
        );
        assert_eq!(clipboard.content(), None, "nothing delivered");
    }

    #[tokio::test]
    async fn removes_hesitation_sounds_when_enabled() {
        let clipboard = FakeClipboard::empty();
        let outcome = run_removing_fillers("Эм-м, давай завтра.", &clipboard).await;
        assert!(matches!(outcome, DictationOutcome::Delivered { .. }));
        assert_eq!(clipboard.content(), Some("Давай завтра.".to_string()));
    }

    #[tokio::test]
    async fn sounds_only_dictation_inserts_nothing() {
        let clipboard = FakeClipboard::empty();
        let outcome = run_removing_fillers("Э-э... хм.", &clipboard).await;
        assert!(matches!(outcome, DictationOutcome::Discarded(_)));
        assert_eq!(
            clipboard.content(),
            None,
            "nothing written to the clipboard"
        );
    }

    // ── silence filter (D8) ──

    #[tokio::test]
    async fn discards_tap_shorter_than_min_ms() {
        // 200 ms < 300 ms — discarded before any transcription.
        let recorder = FakeRecorder::ok(Ok(loud_clip(200, 8000, false)));
        let provider = FakeStt::text("should not be called");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;

        assert_eq!(
            outcome,
            DictationOutcome::Discarded(DiscardReason::TooShort)
        );
        assert_eq!(*provider.calls.lock().unwrap(), 0, "API must not be hit");
        assert_eq!(clipboard.writes().len(), 0, "clipboard untouched");
        assert_eq!(
            emitter.states(),
            vec![
                DictationState::Starting,
                DictationState::Recording,
                DictationState::Done {
                    disposition: Disposition::Discarded,
                    truncated: false
                },
            ],
            "no processing event for a discarded tap"
        );
        assert_eq!(*phase.lock().unwrap(), DictationPhase::Idle);
    }

    #[tokio::test]
    async fn discards_silent_clip_below_rms_floor() {
        // 1 s but amplitude 100/32768 ≈ 0.003 RMS < 0.005 floor.
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 100, false)));
        let provider = FakeStt::text("should not be called");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert_eq!(outcome, DictationOutcome::Discarded(DiscardReason::Silent));
        assert_eq!(*provider.calls.lock().unwrap(), 0);
    }

    #[tokio::test]
    async fn keeps_clip_just_above_rms_floor() {
        // amplitude 200/32768 ≈ 0.0061 RMS > 0.005 floor — must NOT be discarded.
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 200, false)));
        let provider = FakeStt::text("на грани");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(matches!(outcome, DictationOutcome::Delivered { .. }));
        assert_eq!(clipboard.content(), Some("на грани".to_string()));
    }

    #[tokio::test]
    async fn discards_empty_transcript_without_writing_clipboard() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("   \n  ");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert_eq!(
            outcome,
            DictationOutcome::Discarded(DiscardReason::EmptyTranscript)
        );
        assert_eq!(
            clipboard.writes().len(),
            0,
            "empty transcript must not touch clipboard"
        );
    }

    // ── device fallback (D6) ──

    #[tokio::test]
    async fn recorder_fallback_to_default_still_delivers() {
        // D6: a pinned device that has vanished falls back to the system default
        // (fell_back_to_default = true). That is a warning, never an error — the
        // pipeline must proceed to a normal delivery.
        let recorder = FakeRecorder::ok_fell_back(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("на дефолтном микрофоне");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(
            matches!(outcome, DictationOutcome::Delivered { .. }),
            "fallback must not fail the dictation: {outcome:?}"
        );
        assert_eq!(
            clipboard.content(),
            Some("на дефолтном микрофоне".to_string())
        );
    }

    // ── error paths ──

    #[tokio::test]
    async fn recorder_start_error_surfaces_russian_error() {
        let recorder = FakeRecorder::start_fails(RecorderError::PermissionDenied);
        let provider = FakeStt::text("unused");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(matches!(outcome, DictationOutcome::Failed { .. }));
        let states = emitter.states();
        assert!(
            !states.contains(&DictationState::Recording),
            "a failed start must never signal readiness"
        );
        assert!(matches!(states.last(), Some(DictationState::Error { .. })));
        if let Some(DictationState::Error { message }) = states.last() {
            assert!(message.contains("Конфиденциальность"), "got: {message}");
        }
        assert_eq!(*phase.lock().unwrap(), DictationPhase::Idle);
    }

    #[tokio::test]
    async fn recorder_stop_device_lost_surfaces_error() {
        let recorder = FakeRecorder::ok(Err(RecorderError::DeviceLost("unplugged".into())));
        let provider = FakeStt::text("unused");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(matches!(outcome, DictationOutcome::Failed { .. }));
        assert_eq!(*provider.calls.lock().unwrap(), 0);
        assert!(matches!(
            emitter.states().last(),
            Some(DictationState::Error { .. })
        ));
    }

    #[tokio::test]
    async fn transcribe_auth_error_surfaces_russian_error() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::err(SttError::Auth);
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(matches!(outcome, DictationOutcome::Failed { .. }));
        assert_eq!(clipboard.writes().len(), 0);
        if let Some(DictationState::Error { message }) = emitter.states().last() {
            assert!(message.contains("401"), "got: {message}");
        } else {
            panic!("expected error state");
        }
    }

    #[tokio::test]
    async fn clipboard_failure_surfaces_error() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("текст");
        let inserter = FakeInserter::default();
        // A clipboard that fails every write → busy (D10) → Failed.
        let clipboard = FakeClipboard::set_fails_first(3);
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(matches!(outcome, DictationOutcome::Failed { .. }));
        if let Some(DictationState::Error { message }) = emitter.states().last() {
            assert!(message.contains("Буфер обмена занят"), "got: {message}");
        } else {
            panic!("expected error state");
        }
        assert_eq!(*phase.lock().unwrap(), DictationPhase::Idle);
    }

    // ── truncation (D10) ──

    #[tokio::test]
    async fn truncated_flag_reaches_done_event() {
        let recorder = FakeRecorder::ok(Ok(loud_clip(60_000, 8000, true)));
        let provider = FakeStt::text("длинная речь");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let outcome = run(
            &recorder, &provider, &inserter, &clipboard, &emitter, &phase,
        )
        .await;
        assert!(
            matches!(
                &outcome,
                DictationOutcome::Delivered {
                    truncated: true,
                    duration_ms: 60_000,
                    ..
                }
            ),
            "got: {outcome:?}"
        );
        assert_eq!(
            emitter.states().last(),
            Some(&DictationState::Done {
                disposition: Disposition::Clipboard,
                truncated: true
            }),
            "truncated must ride the done event to the overlay"
        );
    }

    // ── watchdog (D10) ──

    #[tokio::test]
    async fn watchdog_sends_stop_when_release_never_fires() {
        // The release receiver is dropped without ever firing; a 10 ms watchdog
        // must still drive the flow to a delivered result.
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("сработал сторож");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let (_tx, rx) = oneshot::channel(); // never fired; sender kept alive
        let outcome = run_dictation(
            DictationDeps {
                recorder: &recorder,
                provider: &provider,
                translator: None,
                inserter: &inserter,
                clipboard: &clipboard,
                emitter: &emitter,
                phase: &phase,
            },
            DictationOpts {
                device: None,
                lang: None,
                mode: InsertionMode::ClipboardOnly,
                watchdog: Duration::from_millis(10),
                remove_fillers: false,
            },
            rx,
        )
        .await;

        assert!(matches!(outcome, DictationOutcome::Delivered { .. }));
        assert_eq!(clipboard.content(), Some("сработал сторож".to_string()));
    }

    // ── pure helpers ──

    #[test]
    fn discard_reason_boundaries() {
        // exactly at the floor is discarded; above it is kept.
        assert_eq!(discard_reason(299, 0.9), Some(DiscardReason::TooShort));
        assert_eq!(discard_reason(300, 0.004), Some(DiscardReason::Silent));
        assert_eq!(
            discard_reason(300, SILENCE_RMS_THRESHOLD),
            None,
            "exactly at threshold is not below it"
        );
        assert_eq!(discard_reason(300, 0.9), None);
    }

    // ── D8 calibration band (D10) ──

    #[test]
    fn silence_threshold_sits_inside_calibration_band() {
        // D10: the shipped threshold must live strictly between the room-floor
        // floor and the whisper-protecting ceiling. Below the floor, silence
        // passes; above the ceiling, whispers get cut. The values are bound to
        // locals so the comparisons are checked at runtime rather than folded to
        // a constant assertion (which clippy rightly flags as pointless).
        let (floor, threshold, ceiling) = (
            SILENCE_RMS_FLOOR,
            SILENCE_RMS_THRESHOLD,
            SILENCE_RMS_CEILING,
        );
        // Measured day-10 whisper RMS the ceiling must stay under.
        let whisper_rms = 0.0105_f32;
        assert!(
            floor < threshold,
            "threshold {threshold} must clear the noise floor {floor}"
        );
        assert!(
            threshold < ceiling,
            "threshold {threshold} must stay below the whisper ceiling {ceiling}"
        );
        assert!(
            ceiling < whisper_rms,
            "ceiling {ceiling} must not cut whisper ({whisper_rms})"
        );
    }

    #[test]
    fn relaxed_threshold_never_sinks_below_the_floor() {
        // D10 negative of the "halve it" self-destruct rider: relaxing the shipped
        // threshold must clamp at the floor, never reach 0.0025 (below the 0.00396
        // room floor), which would let silence — and thus Whisper hallucinations —
        // through on every clip.
        let relaxed = relaxed_silence_threshold(SILENCE_RMS_THRESHOLD);
        assert!(
            relaxed >= SILENCE_RMS_FLOOR,
            "relaxed threshold {relaxed} must not drop below the floor {SILENCE_RMS_FLOOR}"
        );
        assert!(
            relaxed > MEASURED_NOISE_FLOOR,
            "relaxed threshold {relaxed} must stay above the measured room floor {MEASURED_NOISE_FLOOR}"
        );
        // An already-comfortable threshold relaxes normally (halved), no clamp.
        assert!((relaxed_silence_threshold(0.02) - 0.01).abs() < 1e-6);
        // A pathological tiny input is still clamped up to the floor, never below.
        assert_eq!(relaxed_silence_threshold(0.0), SILENCE_RMS_FLOOR);
    }

    // ── insertion mode → disposition (D12/D13) ──

    /// Run the pipeline to completion under an explicit insertion `mode` and
    /// return the terminal `done` disposition.
    async fn run_with_mode(mode: InsertionMode) -> (DictationOutcome, Vec<DictationState>) {
        let recorder = FakeRecorder::ok(Ok(loud_clip(1000, 8000, false)));
        let provider = FakeStt::text("Привет");
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        let emitter = FakeEmitter::default();
        let phase = Mutex::new(DictationPhase::Idle);

        let (tx, rx) = oneshot::channel();
        tx.send(StopSignal::Release).unwrap();
        let outcome = run_dictation(
            DictationDeps {
                recorder: &recorder,
                provider: &provider,
                translator: None,
                inserter: &inserter,
                clipboard: &clipboard,
                emitter: &emitter,
                phase: &phase,
            },
            DictationOpts {
                device: None,
                lang: None,
                mode,
                watchdog: DEFAULT_WATCHDOG,
                remove_fillers: false,
            },
            rx,
        )
        .await;
        (outcome, emitter.states())
    }

    #[tokio::test]
    async fn paste_mode_emits_pasted_disposition() {
        // Paste mode with an empty clipboard: snapshot is non-text → paste
        // proceeds, no restore → InsertOutcome::Pasted → Disposition::Pasted.
        let (outcome, states) = run_with_mode(InsertionMode::Paste).await;
        assert!(matches!(outcome, DictationOutcome::Delivered { .. }));
        assert_eq!(
            states.last(),
            Some(&DictationState::Done {
                disposition: Disposition::Pasted,
                truncated: false
            }),
            "Paste mode must report `pasted` so the overlay shows «Вставлено»"
        );
    }

    #[tokio::test]
    async fn clipboard_only_mode_emits_clipboard_disposition() {
        // The surviving PR3 contract (D13): ClipboardOnly mode still reports
        // `clipboard` so the overlay shows «Скопировано». This snapshot must
        // outlive PR4.
        let (outcome, states) = run_with_mode(InsertionMode::ClipboardOnly).await;
        assert!(matches!(outcome, DictationOutcome::Delivered { .. }));
        assert_eq!(
            states.last(),
            Some(&DictationState::Done {
                disposition: Disposition::Clipboard,
                truncated: false
            })
        );
    }

    // ── event wire contract (D7) ──

    #[test]
    fn done_clipboard_serializes_to_expected_wire_shape() {
        // The overlay + PR4 depend on this exact shape. `done.disposition ==
        // "clipboard"` is the contract PR4 mutates when it adds auto-paste.
        let json = serde_json::to_value(DictationState::Done {
            disposition: Disposition::Clipboard,
            truncated: false,
        })
        .unwrap();
        assert_eq!(json["kind"], "done");
        assert_eq!(json["disposition"], "clipboard");
        assert_eq!(json["truncated"], false);
    }

    #[test]
    fn done_pasted_serializes_to_expected_wire_shape() {
        // PR4's new variant: the overlay maps `"pasted"` → «Вставлено» (D13). The
        // Rust ↔ TS lock-step depends on this exact string.
        let json = serde_json::to_value(DictationState::Done {
            disposition: Disposition::Pasted,
            truncated: false,
        })
        .unwrap();
        assert_eq!(json["kind"], "done");
        assert_eq!(json["disposition"], "pasted");
    }

    #[test]
    fn done_discarded_and_truncated_serialize() {
        let discarded = serde_json::to_value(DictationState::Done {
            disposition: Disposition::Discarded,
            truncated: false,
        })
        .unwrap();
        assert_eq!(discarded["disposition"], "discarded");

        let truncated = serde_json::to_value(DictationState::Done {
            disposition: Disposition::Clipboard,
            truncated: true,
        })
        .unwrap();
        assert_eq!(truncated["truncated"], true);
    }

    #[test]
    fn recording_processing_error_serialize_with_kind_tag() {
        assert_eq!(
            serde_json::to_value(DictationState::Starting).unwrap()["kind"],
            "starting"
        );
        assert_eq!(
            serde_json::to_value(DictationState::Recording).unwrap()["kind"],
            "recording"
        );
        assert_eq!(
            serde_json::to_value(DictationState::Processing).unwrap()["kind"],
            "processing"
        );
        let err = serde_json::to_value(DictationState::Error {
            message: "ошибка".into(),
        })
        .unwrap();
        assert_eq!(err["kind"], "error");
        assert_eq!(err["message"], "ошибка");
    }
}
