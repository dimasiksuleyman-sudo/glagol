//! Auto-insertion of the recognised text into the **active window** (Sprint 6
//! PR4) — the second half of the user-facing dictation feature.
//!
//! PR3 delivered the transcript to the OS clipboard and stopped there; the user
//! still pressed `Ctrl+V` by hand. PR4 synthesises that paste. The whole path is
//! built as a **pure planner + a seam-driven executor** so it is exercised with
//! no keyboard, no clipboard, and no target application:
//!
//! - [`plan_insertion`] is a pure function: `(snapshot, transcript, mode)` in, a
//!   `Vec<InsertStep>` trace out. Unit tests assert on the exact step order.
//! - [`execute_insertion`] walks a plan against the two seams and returns an
//!   [`InsertOutcome`]. A `FakeInserter` / `FakeClipboard` record the calls and
//!   can fail at any chosen step (D9), so both the **trace** and the **outcome**
//!   are asserted.
//!
//! # Why two seams (D8)
//!
//! Keystroke synthesis and clipboard access are independent. The pipeline
//! runs both inside `spawn_blocking`.
//!
//! On Windows, the inserter waits for modifiers to clear before taking the
//! clipboard snapshot and dispatches one native Ctrl+V batch. An unsafe
//! paste falls back to the clipboard. Pasted means the OS accepted the events,
//! since the application cannot confirm delivery to another window.

use std::time::{Duration, Instant};

#[cfg(windows)]
mod in_app;
#[cfg(any(windows, test))]
mod keyboard;
mod target;

pub use target::PasteOrigin;

#[cfg(not(windows))]
const VK_V: u32 = 0x56;

/// How long to wait after issuing the paste before reading the clipboard back to
/// decide whether to restore (D7). The target app processes `WM_PASTE`
/// **asynchronously** off its own message queue; Windows never signals when it
/// has read the clipboard, so this is a best-effort settle, not a guarantee. The
/// actual per-insertion timing is logged (the D7 rider) so a week of real use
/// replaces this guess with data.
pub const SETTLE_DELAY: Duration = Duration::from_millis(300);

/// Retry budget for the initial clipboard write when the clipboard is locked by
/// another process (a clipboard manager, an RDP session) — `OpenClipboard` is a
/// global Windows mutex (D10). Three attempts, then a loud failure: if we cannot
/// even write the clipboard we have nothing at all, so the user must be told.
const CLIPBOARD_SET_MAX_ATTEMPTS: usize = 3;
/// Delay between clipboard-write retries (D10).
const CLIPBOARD_RETRY_DELAY: Duration = Duration::from_millis(50);

// ── Insertion mode (D12) ────────────────────────────────────────────────

/// Where the recognised text goes. Persisted (as a string) under the
/// `stt_insertion_mode` key in `app_settings`; read in PR4, chosen by a radio
/// button in PR5. Deliberately **two-valued**: a `Type` (per-character) mode is
/// forbidden by the marathon plan and would add a *matched-but-unexecuted* branch
/// on an **input** value, so it is not added until the writer (PR5 UI) exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertionMode {
    /// Write to the clipboard, then synthesise `Ctrl+V` into the active window.
    Paste,
    /// Write to the clipboard only (PR3 behaviour) — the user pastes by hand.
    ClipboardOnly,
}

/// Persisted string for [`InsertionMode::Paste`] — also the default when the key
/// is absent (D12).
pub const INSERTION_MODE_PASTE: &str = "paste";
/// Persisted string for [`InsertionMode::ClipboardOnly`] (D12).
pub const INSERTION_MODE_CLIPBOARD_ONLY: &str = "clipboard_only";

/// Parse the persisted `stt_insertion_mode` value (D12).
///
/// An unknown value is a **loud** fallback: `error!` to the log and drop to
/// [`InsertionMode::ClipboardOnly`], never `Paste`. Silently synthesising
/// keystrokes for a value we do not understand is the worse failure — pasting
/// into the wrong window guesses at the user's intent; clipboard-only never does.
pub fn parse_insertion_mode(raw: &str) -> InsertionMode {
    match raw {
        INSERTION_MODE_PASTE => InsertionMode::Paste,
        INSERTION_MODE_CLIPBOARD_ONLY => InsertionMode::ClipboardOnly,
        other => {
            tracing::error!(
                value = other,
                "unknown stt_insertion_mode; falling back to clipboard-only"
            );
            InsertionMode::ClipboardOnly
        }
    }
}

// ── Plan (D6) ───────────────────────────────────────────────────────────

/// One step in an insertion plan (D6). A plan is a `Vec<InsertStep>` produced by
/// [`plan_insertion`] and consumed by [`execute_insertion`]; steps carry the data
/// they need so the trace is self-describing and directly assertable in tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsertStep {
    /// Write the transcript to the clipboard (retried on a busy clipboard, D10).
    SetText(String),
    /// Synthesise `Ctrl+V` via a raw `VK_V` (D4).
    Paste,
    /// Wait for the target app to read the clipboard (D7). Best-effort — see
    /// [`SETTLE_DELAY`].
    Settle(Duration),
    /// Read the clipboard back and confirm it still holds our transcript before
    /// restoring (D7, race #2). The payload is the transcript we expect to find.
    VerifyOwn(String),
    /// Restore the prior clipboard text (the payload). Only reached when the
    /// snapshot was text (D7, condition 1); executed only when [`VerifyOwn`]
    /// confirmed ownership (condition 2) and the paste did not fail (condition 3).
    ///
    /// [`VerifyOwn`]: InsertStep::VerifyOwn
    Restore(String),
}

/// Build the insertion plan from the pre-read clipboard `snapshot`, the
/// `transcript`, and the `mode` (D6). Pure — no IO, no logging.
///
/// - [`InsertionMode::ClipboardOnly`] → just `[SetText]`; the user pastes by hand.
/// - [`InsertionMode::Paste`] → `SetText → Paste`, plus
///   `Settle → VerifyOwn → Restore` **iff** the snapshot was `Ok` (text). A
///   non-text snapshot (image, files → `Err`) leaves nothing to restore, so all
///   three steps — including the [`SETTLE_DELAY`] wait — are omitted entirely
///   (D7 condition 1 / D12): the settle exists only to give the target app time
///   to read the paste *before we overwrite the clipboard back*, so with no
///   restore ahead it is 300 ms of pure latency. The 300 ms value itself is not
///   touched (the timing rider is still gathering data); only its placement moves.
pub fn plan_insertion(
    snapshot: Result<String, String>,
    transcript: &str,
    mode: InsertionMode,
) -> Vec<InsertStep> {
    match mode {
        InsertionMode::ClipboardOnly => vec![InsertStep::SetText(transcript.to_string())],
        InsertionMode::Paste => {
            let mut steps = vec![
                InsertStep::SetText(transcript.to_string()),
                InsertStep::Paste,
            ];
            // Settle + Restore are only meaningful when the prior clipboard was
            // text: settle so the target reads our paste, then restore what was
            // there. A non-text snapshot skips all three (D12).
            if let Ok(prior) = snapshot {
                steps.push(InsertStep::Settle(SETTLE_DELAY));
                steps.push(InsertStep::VerifyOwn(transcript.to_string()));
                steps.push(InsertStep::Restore(prior));
            }
            steps
        }
    }
}

// ── Outcome ─────────────────────────────────────────────────────────────

/// What [`execute_insertion`] achieved. Mapped to a `Disposition` at the pipeline
/// boundary: `Pasted → pasted`, `ClipboardOnly → clipboard`, `Failed → error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertOutcome {
    /// Paste was dispatched to the OS or acknowledged by our own editor.
    Pasted,
    /// The transcript is in the clipboard but no paste happened — either the mode
    /// was [`InsertionMode::ClipboardOnly`], or the paste keystroke failed and we
    /// deliberately left the text on the clipboard for a manual `Ctrl+V`.
    ClipboardOnly,
    /// The clipboard write itself failed after retries (D10) — nothing was
    /// delivered anywhere; the user must be told loudly.
    Failed,
}

// ── Seams (D8) ──────────────────────────────────────────────────────────

/// Keystroke synthesis into the active window. Preparation can wait without
/// touching the clipboard, then pass the original focus target to dispatch.
pub trait TextInserter: Clone + Send + 'static {
    type Target;

    /// Deliver to our own window, returning `None` for other applications.
    fn insert_in_app(&self, _text: &str) -> Option<bool> {
        None
    }

    /// Decide whether it is safe to prepare the paste.
    fn prepare_paste(&self) -> Result<Self::Target, String>;

    /// Send Ctrl+V if the prepared target can still accept the chord.
    fn paste(&self, target: Self::Target) -> Result<(), String>;
}

/// Clipboard get/set (D8). Real impl: [`ArboardClipboard`] (reuses the `arboard`
/// dependency from PR3). `Clone + Send + 'static`; the real impl opens a fresh
/// `arboard::Clipboard` per call.
pub trait ClipboardAccess: Clone + Send + 'static {
    /// Read the clipboard as text. `Err` when the clipboard holds a non-text
    /// payload (image, files) or is inaccessible — the snapshot then cannot be
    /// restored (D7).
    fn get_text(&self) -> Result<String, String>;
    /// Replace the clipboard contents with `text`.
    fn set_text(&self, text: &str) -> Result<(), String>;
}

// ── No-restore reasons (D7) ─────────────────────────────────────────────

/// Why a restore did not happen. Each maps to a **distinct** trace line (D7), so
/// when a week of logs is read the three cases are three different signals, not
/// one. Single source of truth for the strings — the executor emits
/// [`NoRestoreReason::message`], never a bare literal, so a message cannot drift
/// away from the `no_restore_reason_messages_are_exact` test that pins it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NoRestoreReason {
    /// The clipboard snapshot was non-text (image/files) — nothing to restore.
    NonTextSnapshot,
    /// The clipboard was overwritten between our `SetText` and the verify read.
    BufferChanged,
    /// The paste keystroke failed — the transcript is left for a manual `Ctrl+V`.
    PasteFailed,
}

impl NoRestoreReason {
    /// The exact, distinct Russian trace line for this reason (D7).
    const fn message(self) -> &'static str {
        match self {
            NoRestoreReason::NonTextSnapshot => "рестор пропущен: снапшот не-текст",
            NoRestoreReason::BufferChanged => "рестор отменён: буфер изменился",
            NoRestoreReason::PasteFailed => "рестор не выполнялся: вставка провалилась",
        }
    }
}

// ── Executor (D6) ───────────────────────────────────────────────────────

/// Take the clipboard snapshot, plan, and run one insertion end-to-end (D6/D7).
///
/// This is the single function the pipeline calls inside `spawn_blocking`. It
/// owns the three "no restore" log reasons (D7, [`NoRestoreReason`]) so each
/// shows a *distinct* message when the logs are read after a week of use.
pub fn insert_transcript<I: TextInserter, C: ClipboardAccess>(
    inserter: &I,
    clipboard: &C,
    transcript: &str,
    mode: InsertionMode,
) -> InsertOutcome {
    let target = if mode == InsertionMode::Paste {
        let start = Instant::now();
        match inserter.insert_in_app(transcript) {
            Some(true) => {
                log_timing(start, InsertOutcome::Pasted);
                return InsertOutcome::Pasted;
            }
            Some(false) => None,
            None => match inserter.prepare_paste() {
                Ok(target) => Some(target),
                Err(reason) => {
                    tracing::warn!(reason, "automatic paste skipped; keeping text in clipboard");
                    None
                }
            },
        }
    } else {
        None
    };
    let (snapshot, mode) = if target.is_some() {
        let snapshot = clipboard.get_text();
        if snapshot.is_err() {
            tracing::warn!("{}", NoRestoreReason::NonTextSnapshot.message());
        }
        (snapshot, InsertionMode::Paste)
    } else {
        (
            Err("clipboard-only mode: no snapshot".into()),
            InsertionMode::ClipboardOnly,
        )
    };

    let plan = plan_insertion(snapshot, transcript, mode);
    execute_insertion(&plan, inserter, clipboard, target)
}

/// Walk a plan against the seams and return the outcome (D6). Separated from
/// [`insert_transcript`] so the pure planner and the executor are tested
/// independently: a test can hand-build any plan (including zero-delay `Settle`s)
/// and assert on both the recorded seam calls and the returned [`InsertOutcome`].
pub fn execute_insertion<I: TextInserter, C: ClipboardAccess>(
    plan: &[InsertStep],
    inserter: &I,
    clipboard: &C,
    mut target: Option<I::Target>,
) -> InsertOutcome {
    let start = Instant::now();
    let mut pasted = false;
    // Ownership of the clipboard is unknown until VerifyOwn runs; a Restore is
    // only ever emitted after a VerifyOwn, so this default is never observed by a
    // Restore step. It stays `false` so a missing verify can never restore blind.
    let mut owns_clipboard = false;

    for step in plan {
        match step {
            InsertStep::SetText(text) => {
                if let Err(e) = write_clipboard_with_retry(clipboard, text) {
                    tracing::error!(
                        error = %e,
                        attempts = CLIPBOARD_SET_MAX_ATTEMPTS,
                        "clipboard write failed after retries (clipboard busy)"
                    );
                    return InsertOutcome::Failed;
                }
            }
            InsertStep::Paste => {
                let result = target
                    .take()
                    .ok_or_else(|| "paste was not prepared".to_string())
                    .and_then(|target| inserter.paste(target));
                if let Err(e) = result {
                    // D7 condition 3 + D9 scenario 3: the transcript is already on
                    // the clipboard, so leave it there for a manual Ctrl+V and do
                    // not restore. Every step after Paste is paste-dependent, so
                    // returning here is equivalent to skipping them.
                    tracing::warn!(error = %e, "{}", NoRestoreReason::PasteFailed.message());
                    log_timing(start, InsertOutcome::ClipboardOnly);
                    return InsertOutcome::ClipboardOnly;
                }
                pasted = true;
            }
            InsertStep::Settle(delay) => std::thread::sleep(*delay),
            InsertStep::VerifyOwn(expected) => {
                owns_clipboard =
                    matches!(clipboard.get_text(), Ok(current) if &current == expected);
            }
            InsertStep::Restore(prior) => {
                if owns_clipboard {
                    if let Err(e) = clipboard.set_text(prior) {
                        // Restore is best-effort: the paste already succeeded, so a
                        // failed restore must NOT downgrade the outcome (D9
                        // scenario 5). Worst case: the transcript lingers on the
                        // clipboard instead of the prior text.
                        tracing::warn!(error = %e, "clipboard restore failed; paste already succeeded");
                    }
                } else {
                    // D7 reason 2 / race #2: someone wrote the clipboard between
                    // our SetText and now — do not clobber their content. `warn`
                    // like the other two no-restore reasons, so all three land in
                    // the release log under the base `warn` directive (D14), not
                    // only via the dictation=debug clause.
                    tracing::warn!("{}", NoRestoreReason::BufferChanged.message());
                }
            }
        }
    }

    let outcome = if pasted {
        InsertOutcome::Pasted
    } else {
        InsertOutcome::ClipboardOnly
    };
    log_timing(start, outcome);
    outcome
}

/// Write `text` to the clipboard, retrying a busy clipboard up to
/// [`CLIPBOARD_SET_MAX_ATTEMPTS`] times (D10).
fn write_clipboard_with_retry<C: ClipboardAccess>(clipboard: &C, text: &str) -> Result<(), String> {
    let mut last_err = String::new();
    for attempt in 1..=CLIPBOARD_SET_MAX_ATTEMPTS {
        match clipboard.set_text(text) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = e;
                if attempt < CLIPBOARD_SET_MAX_ATTEMPTS {
                    std::thread::sleep(CLIPBOARD_RETRY_DELAY);
                }
            }
        }
    }
    Err(last_err)
}

/// The D7 timing rider: record how long an insertion actually took, so the 300 ms
/// `Settle` guess can be replaced with data from real use.
fn log_timing(start: Instant, outcome: InsertOutcome) {
    tracing::debug!(
        elapsed_ms = start.elapsed().as_millis() as u64,
        ?outcome,
        "dictation insertion executed"
    );
}

// ── Real implementations ────────────────────────────────────────────────

/// The production inserter, with native input on Windows and Enigo elsewhere.
#[derive(Clone)]
pub struct SystemInserter {
    #[cfg(windows)]
    origin: PasteOrigin,
    #[cfg(windows)]
    app: tauri::AppHandle,
}

impl SystemInserter {
    /// Use the foreground window captured at the start of this dictation.
    pub fn new(_app: &tauri::AppHandle, _origin: PasteOrigin) -> Self {
        Self {
            #[cfg(windows)]
            origin: _origin,
            #[cfg(windows)]
            app: _app.clone(),
        }
    }
}

#[cfg(windows)]
impl TextInserter for SystemInserter {
    type Target = PasteOrigin;

    fn insert_in_app(&self, text: &str) -> Option<bool> {
        if !self.origin.belongs_to_current_process() {
            return None;
        }
        let result = in_app::deliver(&self.app, self.origin, text);
        tracing::debug!(target: "glagol_lib::paste_diagnostics", ?result, "dictation delivery to main window");
        Some(matches!(result, in_app::Delivery::Inserted))
    }

    fn prepare_paste(&self) -> Result<Self::Target, String> {
        keyboard::prepare(self.origin)
    }

    fn paste(&self, target: Self::Target) -> Result<(), String> {
        keyboard::paste(target)
    }
}

#[cfg(not(windows))]
impl SystemInserter {
    fn release_modifiers(&self) -> Result<(), String> {
        use enigo::{Direction::Release, Key, Keyboard};
        let mut enigo =
            enigo::Enigo::new(&enigo::Settings::default()).map_err(|e| e.to_string())?;
        // A failed individual release is not fatal to the sequence; report the
        // first error but attempt all three so no modifier is left held.
        // Control is absent by design — the paste chord ([`Self::paste`]) presses
        // and releases it itself (D4), so releasing it here would fight that.
        let mut first_err: Option<String> = None;
        for key in [Key::Shift, Key::Alt, Key::Meta] {
            if let Err(e) = enigo.key(key, Release) {
                first_err.get_or_insert_with(|| e.to_string());
            }
        }
        match first_err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

#[cfg(not(windows))]
impl TextInserter for SystemInserter {
    type Target = ();

    fn prepare_paste(&self) -> Result<Self::Target, String> {
        Ok(())
    }

    fn paste(&self, (): Self::Target) -> Result<(), String> {
        if let Err(e) = self.release_modifiers() {
            tracing::warn!(error = %e, "failed to release modifiers before paste");
        }
        use enigo::{
            Direction::{Click, Press, Release},
            Key, Keyboard,
        };
        let mut enigo =
            enigo::Enigo::new(&enigo::Settings::default()).map_err(|e| e.to_string())?;
        enigo.key(Key::Control, Press).map_err(|e| e.to_string())?;
        // D4: raw VK for V, NEVER `Key::Unicode('v')`. Under a Russian keyboard
        // layout `'v'` has no VK mapping, so enigo would fall back to
        // `KEYEVENTF_UNICODE` (verified in the 0.6.1 source) and the Ctrl+V would
        // not register as a paste. `Key::Other(0x56)` sends a raw `wVk`,
        // layout-independent. Do not "simplify" this to `Key::Unicode`.
        let paste_result = enigo
            .key(Key::Other(VK_V), Click)
            .map_err(|e| e.to_string());
        // Always attempt to release Control, even if the V click failed, so we do
        // not leave Ctrl stuck down (the Drop safety net covers a panic; this
        // covers the ordinary error path).
        let release_result = enigo.key(Key::Control, Release).map_err(|e| e.to_string());
        paste_result.and(release_result)
    }
}

/// The production [`ClipboardAccess`] — get/set via `arboard` (D8), reusing the
/// PR3 dependency. A zero-field unit struct: `arboard::Clipboard` is not `Clone`
/// and the documented pattern is one handle per operation, so each call opens a
/// fresh handle. `arboard` is built with `default-features = false`, so only the
/// text path is compiled in (never the `image` crate).
#[derive(Clone, Copy, Default)]
pub struct ArboardClipboard;

impl ClipboardAccess for ArboardClipboard {
    fn get_text(&self) -> Result<String, String> {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        clipboard.get_text().map_err(|e| e.to_string())
    }

    fn set_text(&self, text: &str) -> Result<(), String> {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        clipboard.set_text(text).map_err(|e| e.to_string())
    }
}

// ── Test doubles (shared with the pipeline tests) ───────────────────────

#[cfg(test)]
pub(crate) mod fakes {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// A [`TextInserter`] that records every call and can fail at a chosen step
    /// (D9). `Clone` shares one `Arc<Mutex<..>>` so a clone handed to
    /// `spawn_blocking` and the test's handle observe the same trace.
    #[derive(Clone, Default)]
    pub(crate) struct FakeInserter {
        inner: Arc<Mutex<FakeInserterState>>,
    }

    #[derive(Default)]
    struct FakeInserterState {
        in_app_texts: Vec<String>,
        calls: Vec<&'static str>,
        fail_paste: bool,
        fail_preparation: bool,
        in_app: Option<bool>,
    }

    impl FakeInserter {
        pub(crate) fn own_window(inserted: bool) -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeInserterState {
                    in_app: Some(inserted),
                    ..Default::default()
                })),
            }
        }

        pub(crate) fn failing_paste() -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeInserterState {
                    fail_paste: true,
                    ..Default::default()
                })),
            }
        }
        pub(crate) fn blocked_preparation() -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeInserterState {
                    fail_preparation: true,
                    ..Default::default()
                })),
            }
        }

        pub(crate) fn calls(&self) -> Vec<&'static str> {
            self.inner.lock().unwrap().calls.clone()
        }

        pub(crate) fn in_app_texts(&self) -> Vec<String> {
            self.inner.lock().unwrap().in_app_texts.clone()
        }
    }

    impl TextInserter for FakeInserter {
        type Target = ();

        fn insert_in_app(&self, text: &str) -> Option<bool> {
            let mut state = self.inner.lock().unwrap();
            if state.in_app.is_some() {
                state.calls.push("insert_in_app");
                state.in_app_texts.push(text.to_owned());
            }
            state.in_app
        }

        fn prepare_paste(&self) -> Result<Self::Target, String> {
            let mut s = self.inner.lock().unwrap();
            s.calls.push("prepare_paste");
            if s.fail_preparation {
                Err("mock modifiers remained down".into())
            } else {
                Ok(())
            }
        }
        fn paste(&self, (): Self::Target) -> Result<(), String> {
            let mut s = self.inner.lock().unwrap();
            s.calls.push("paste");
            if s.fail_paste {
                Err("mock paste failure".into())
            } else {
                Ok(())
            }
        }
    }

    /// A [`ClipboardAccess`] simulating the OS clipboard with configurable
    /// failure injection (D9/D10). All state is behind one shared `Arc<Mutex>`.
    #[derive(Clone)]
    pub(crate) struct FakeClipboard {
        inner: Arc<Mutex<FakeClipboardState>>,
    }

    #[derive(Default)]
    struct FakeClipboardState {
        /// Simulated clipboard text; `None` models a non-text payload.
        content: Option<String>,
        /// Force `get_text` to error (non-text snapshot — image/files).
        get_err: bool,
        /// Fail the first N `set_text` calls (busy clipboard, D10).
        set_fail_first_n: usize,
        /// Total `set_text` attempts seen.
        set_attempts: usize,
        /// External write injected right before the VerifyOwn read: on the get
        /// call at this 1-based index, overwrite `content` first (race #2, D7).
        external_write_on_get: Option<(usize, String)>,
        /// 1-based count of `get_text` calls.
        get_calls: usize,
        /// Ordered trace of successfully written values.
        writes: Vec<String>,
    }

    impl FakeClipboard {
        /// Empty clipboard, no failures.
        pub(crate) fn empty() -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeClipboardState::default())),
            }
        }
        /// Clipboard pre-loaded with text `prior` (the thing a restore must put
        /// back).
        pub(crate) fn with_text(prior: &str) -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeClipboardState {
                    content: Some(prior.to_string()),
                    ..Default::default()
                })),
            }
        }
        /// A clipboard whose snapshot read fails (image/files — non-text).
        pub(crate) fn non_text_snapshot() -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeClipboardState {
                    get_err: true,
                    ..Default::default()
                })),
            }
        }
        /// Fail the first `n` `set_text` calls, then succeed (busy clipboard).
        pub(crate) fn set_fails_first(n: usize) -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeClipboardState {
                    set_fail_first_n: n,
                    ..Default::default()
                })),
            }
        }
        /// Snapshot returns text `prior`, but the first `n` `set_text` calls fail
        /// — models "the write failed even though a snapshot was taken".
        pub(crate) fn with_text_set_fails(prior: &str, n: usize) -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeClipboardState {
                    content: Some(prior.to_string()),
                    set_fail_first_n: n,
                    ..Default::default()
                })),
            }
        }
        /// Text `prior` present, but a third party overwrites the clipboard with
        /// `intruder` right before the VerifyOwn read (get call #2: #1 is the
        /// snapshot, #2 is the verify).
        pub(crate) fn overwritten_before_verify(prior: &str, intruder: &str) -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeClipboardState {
                    content: Some(prior.to_string()),
                    external_write_on_get: Some((2, intruder.to_string())),
                    ..Default::default()
                })),
            }
        }

        /// Current simulated clipboard content.
        pub(crate) fn content(&self) -> Option<String> {
            self.inner.lock().unwrap().content.clone()
        }
        /// Ordered trace of successful writes.
        pub(crate) fn writes(&self) -> Vec<String> {
            self.inner.lock().unwrap().writes.clone()
        }
        /// Total `set_text` attempts (including failed retries).
        pub(crate) fn set_attempts(&self) -> usize {
            self.inner.lock().unwrap().set_attempts
        }
    }

    impl ClipboardAccess for FakeClipboard {
        fn get_text(&self) -> Result<String, String> {
            let mut s = self.inner.lock().unwrap();
            s.get_calls += 1;
            let this_get = s.get_calls;
            if let Some((at, intruder)) = s.external_write_on_get.clone() {
                if this_get == at {
                    s.content = Some(intruder);
                }
            }
            if s.get_err {
                return Err("clipboard holds non-text data".into());
            }
            s.content
                .clone()
                .ok_or_else(|| "clipboard is empty / non-text".into())
        }
        fn set_text(&self, text: &str) -> Result<(), String> {
            let mut s = self.inner.lock().unwrap();
            s.set_attempts += 1;
            if s.set_attempts <= s.set_fail_first_n {
                return Err("clipboard busy".into());
            }
            s.content = Some(text.to_string());
            s.writes.push(text.to_string());
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fakes::{FakeClipboard, FakeInserter};
    use super::*;

    const TRANSCRIPT: &str = "привет мир";
    const PRIOR: &str = "старый буфер";

    // ── parse_insertion_mode (D12) ──

    #[test]
    fn parse_mode_known_values() {
        assert_eq!(parse_insertion_mode("paste"), InsertionMode::Paste);
        assert_eq!(
            parse_insertion_mode("clipboard_only"),
            InsertionMode::ClipboardOnly
        );
    }

    #[test]
    fn parse_mode_unknown_falls_back_to_clipboard_only() {
        // D12: an unknown value must NOT silently become Paste.
        assert_eq!(parse_insertion_mode("type"), InsertionMode::ClipboardOnly);
        assert_eq!(parse_insertion_mode(""), InsertionMode::ClipboardOnly);
    }

    // ── plan_insertion trace (D6) ──

    #[test]
    fn plan_paste_with_text_snapshot_has_full_ordered_trace() {
        let plan = plan_insertion(Ok(PRIOR.to_string()), TRANSCRIPT, InsertionMode::Paste);
        assert_eq!(
            plan,
            vec![
                InsertStep::SetText(TRANSCRIPT.to_string()),
                InsertStep::Paste,
                InsertStep::Settle(SETTLE_DELAY),
                InsertStep::VerifyOwn(TRANSCRIPT.to_string()),
                InsertStep::Restore(PRIOR.to_string()),
            ]
        );
    }

    #[test]
    fn plan_paste_orders_settle_before_verify_before_restore() {
        let plan = plan_insertion(Ok(PRIOR.to_string()), TRANSCRIPT, InsertionMode::Paste);
        let pos = |pred: fn(&InsertStep) -> bool| plan.iter().position(pred).unwrap();
        let settle = pos(|s| matches!(s, InsertStep::Settle(_)));
        let verify = pos(|s| matches!(s, InsertStep::VerifyOwn(_)));
        let restore = pos(|s| matches!(s, InsertStep::Restore(_)));
        assert!(settle < verify, "Settle must precede VerifyOwn");
        assert!(verify < restore, "VerifyOwn must precede Restore");
    }

    #[test]
    fn plan_paste_with_nontext_snapshot_omits_settle_verify_and_restore() {
        // D7 condition 1 + D12: a non-text snapshot (Err) leaves nothing to
        // restore, so Settle/VerifyOwn/Restore are all dropped — the settle only
        // exists to precede a restore, so without one it is pure latency.
        let plan = plan_insertion(Err("non-text".into()), TRANSCRIPT, InsertionMode::Paste);
        assert_eq!(
            plan,
            vec![
                InsertStep::SetText(TRANSCRIPT.to_string()),
                InsertStep::Paste,
            ]
        );
        assert!(!plan.iter().any(|s| matches!(s, InsertStep::Restore(_))));
    }

    #[test]
    fn plan_paste_nontext_skips_settle_but_text_keeps_it() {
        // D12 focus: the 300 ms Settle is present exactly when there is a text
        // clipboard to restore, and absent when there is not — no wasted wait.
        let text = plan_insertion(Ok(PRIOR.to_string()), TRANSCRIPT, InsertionMode::Paste);
        let nontext = plan_insertion(Err("img".into()), TRANSCRIPT, InsertionMode::Paste);
        assert!(
            text.iter().any(|s| matches!(s, InsertStep::Settle(_))),
            "text snapshot keeps the settle before restore"
        );
        assert!(
            !nontext.iter().any(|s| matches!(s, InsertStep::Settle(_))),
            "non-text snapshot must not pay the 300 ms settle it can't use"
        );
    }

    #[test]
    fn plan_clipboard_only_is_just_set_text() {
        let plan = plan_insertion(
            Ok(PRIOR.to_string()),
            TRANSCRIPT,
            InsertionMode::ClipboardOnly,
        );
        assert_eq!(plan, vec![InsertStep::SetText(TRANSCRIPT.to_string())]);
    }

    // ── happy path: restore fires when all three conditions hold (D7) ──

    #[test]
    fn paste_with_text_snapshot_pastes_and_restores() {
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::with_text(PRIOR);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Pasted);
        assert_eq!(inserter.calls(), vec!["prepare_paste", "paste"]);
        // Wrote the transcript, then restored the prior text.
        assert_eq!(clipboard.writes(), vec![TRANSCRIPT, PRIOR]);
        assert_eq!(clipboard.content(), Some(PRIOR.to_string()));
    }

    // ── D9 hostile fakes: assert on trace AND outcome ──

    #[test]
    fn d9_set_text_fails_immediately_is_failed() {
        // set_text fails on every attempt → Failed, nothing pasted.
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::set_fails_first(CLIPBOARD_SET_MAX_ATTEMPTS);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Failed);
        assert!(
            inserter.calls() == ["prepare_paste"],
            "no paste keystrokes if we never wrote"
        );
        assert!(clipboard.writes().is_empty());
    }

    #[test]
    fn d9_set_text_fails_after_snapshot_is_failed_no_restore() {
        // D9 scenario 2: the snapshot succeeds (prior text present), but the write
        // fails → Failed. Because we never wrote the transcript, there is nothing
        // to restore and the prior text is left untouched on the clipboard.
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::with_text_set_fails(PRIOR, CLIPBOARD_SET_MAX_ATTEMPTS);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Failed);
        assert!(
            inserter.calls() == ["prepare_paste"],
            "no paste keystrokes if we never wrote"
        );
        assert!(
            clipboard.writes().is_empty(),
            "restore impossible: never wrote"
        );
        assert_eq!(
            clipboard.content(),
            Some(PRIOR.to_string()),
            "prior clipboard text is left intact"
        );
    }

    #[test]
    fn d9_paste_fails_leaves_transcript_and_skips_restore() {
        // D9 scenario 3: paste keystroke fails → ClipboardOnly, transcript stays,
        // restore NOT performed.
        let inserter = FakeInserter::failing_paste();
        let clipboard = FakeClipboard::with_text(PRIOR);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::ClipboardOnly);
        assert_eq!(inserter.calls(), vec!["prepare_paste", "paste"]);
        // Only the transcript was written; the prior text was never restored.
        assert_eq!(clipboard.writes(), vec![TRANSCRIPT]);
        assert_eq!(clipboard.content(), Some(TRANSCRIPT.to_string()));
    }

    #[test]
    fn d9_nontext_snapshot_continues_paste_skips_restore() {
        // D9 scenario 4: snapshot fails (image) → paste proceeds, restore skipped.
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::non_text_snapshot();

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Pasted);
        assert_eq!(inserter.calls(), vec!["prepare_paste", "paste"]);
        // Wrote only the transcript; nothing to restore.
        assert_eq!(clipboard.writes(), vec![TRANSCRIPT]);
    }

    #[test]
    fn d9_restore_failure_does_not_mask_paste_success() {
        // D9 scenario 5: the restore write fails → outcome stays Pasted.
        // set_fails_first(2): attempt #1 = SetText transcript FAILS, retry #2
        // FAILS... that would be Failed, not what we want. Instead we need the
        // FIRST write (transcript) to succeed and the SECOND (restore) to fail.
        // Model it by hand-building the plan and a clipboard that fails its 2nd
        // successful-slot write.
        let inserter = FakeInserter::default();
        let clipboard = RestoreFailingClipboard::new(PRIOR);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(
            outcome,
            InsertOutcome::Pasted,
            "restore failure must not downgrade"
        );
    }

    #[test]
    fn d9_buffer_changed_before_restore_cancels_restore() {
        // D7 race #2 / D9 scenario 6: someone overwrites the clipboard between our
        // SetText and the verify read → restore is cancelled, the intruder's
        // content is kept. Driven through the full `insert_transcript` path so the
        // snapshot is get #1 and the verify is get #2 (where the intruder writes).
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::overwritten_before_verify(PRIOR, "чужой текст");

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Pasted);
        // The prior text was NEVER written back — only the transcript write shows.
        assert_eq!(clipboard.writes(), vec![TRANSCRIPT.to_string()]);
        assert_eq!(clipboard.content(), Some("чужой текст".to_string()));
    }

    // ── D10 clipboard-busy retry ──

    #[test]
    fn d10_clipboard_busy_three_retries_then_failed() {
        // Exactly 3 failed attempts → Failed (retries exhausted).
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::set_fails_first(CLIPBOARD_SET_MAX_ATTEMPTS);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Failed);
        assert_eq!(
            clipboard.set_attempts(),
            CLIPBOARD_SET_MAX_ATTEMPTS,
            "must try exactly the retry budget"
        );
    }

    #[test]
    fn d10_clipboard_busy_recovers_within_budget() {
        // Fails twice, succeeds on the third → proceeds to a normal paste.
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::set_fails_first(CLIPBOARD_SET_MAX_ATTEMPTS - 1);

        let outcome = insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);

        assert_eq!(outcome, InsertOutcome::Pasted);
    }

    // ── ClipboardOnly mode ──

    #[test]
    fn clipboard_only_writes_text_without_pasting() {
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();

        let outcome = insert_transcript(
            &inserter,
            &clipboard,
            TRANSCRIPT,
            InsertionMode::ClipboardOnly,
        );

        assert_eq!(outcome, InsertOutcome::ClipboardOnly);
        assert!(
            inserter.calls().is_empty(),
            "no keystrokes in clipboard-only mode"
        );
        assert_eq!(clipboard.writes(), vec![TRANSCRIPT.to_string()]);
    }

    // ── NEGATIVE REGRESSION CYCLE 1: VerifyOwn is load-bearing ──
    //
    // `d9_buffer_changed_before_restore_cancels_restore` is the guard test. To
    // prove VerifyOwn is causal, comment out the `owns_clipboard = matches!(...)`
    // assignment in `execute_insertion` (leaving `owns_clipboard = false`) — then
    // Restore never runs and the intruder's content is kept, but so is the
    // no-restore for a legitimate own... Actually the load-bearing direction is:
    // replace the VerifyOwn arm with `owns_clipboard = true;` (restore blindly).
    // Then this test fails: the prior text WOULD be written back over the
    // intruder, so `writes()` becomes `[TRANSCRIPT, PRIOR]` and `content()`
    // becomes PRIOR. Restore the real check → green again. Verified manually.

    #[test]
    fn own_window_uses_the_frontend_or_clipboard_without_synthetic_input() {
        for (mode, inserted, expected, calls, clipboard_text) in [
            (
                InsertionMode::Paste,
                true,
                InsertOutcome::Pasted,
                &["insert_in_app"][..],
                PRIOR,
            ),
            (
                InsertionMode::Paste,
                false,
                InsertOutcome::ClipboardOnly,
                &["insert_in_app"][..],
                TRANSCRIPT,
            ),
            (
                InsertionMode::ClipboardOnly,
                true,
                InsertOutcome::ClipboardOnly,
                &[][..],
                TRANSCRIPT,
            ),
        ] {
            let inserter = FakeInserter::own_window(inserted);
            let clipboard = FakeClipboard::with_text(PRIOR);
            assert_eq!(
                insert_transcript(&inserter, &clipboard, TRANSCRIPT, mode),
                expected
            );
            assert_eq!(inserter.calls(), calls);
            assert_eq!(clipboard.content().as_deref(), Some(clipboard_text));
        }
    }

    #[test]
    fn blocked_preparation_keeps_transcript_in_clipboard_without_pasting() {
        let inserter = FakeInserter::blocked_preparation();
        let clipboard = FakeClipboard::with_text(PRIOR);
        assert_eq!(
            insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste),
            InsertOutcome::ClipboardOnly
        );
        assert_eq!(inserter.calls(), vec!["prepare_paste"]);
        assert_eq!(clipboard.writes(), vec![TRANSCRIPT]);
    }

    // ── outcome → disposition-relevant smoke (executor determinism) ──

    #[test]
    fn empty_plan_is_clipboard_only_outcome() {
        // Defensive: an empty plan pastes nothing.
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::empty();
        assert_eq!(
            execute_insertion(&[], &inserter, &clipboard, None),
            InsertOutcome::ClipboardOnly
        );
    }

    // ── the three "no restore" reasons are distinct AND correctly wired (D7) ──

    #[test]
    fn no_restore_reason_messages_are_exact_and_distinct() {
        // Pins the exact D7 strings so a refactor cannot silently reword one, and
        // asserts all three differ — the whole point is three separate signals.
        assert_eq!(
            NoRestoreReason::NonTextSnapshot.message(),
            "рестор пропущен: снапшот не-текст"
        );
        assert_eq!(
            NoRestoreReason::BufferChanged.message(),
            "рестор отменён: буфер изменился"
        );
        assert_eq!(
            NoRestoreReason::PasteFailed.message(),
            "рестор не выполнялся: вставка провалилась"
        );
        let set: std::collections::HashSet<&str> = [
            NoRestoreReason::NonTextSnapshot.message(),
            NoRestoreReason::BufferChanged.message(),
            NoRestoreReason::PasteFailed.message(),
        ]
        .into_iter()
        .collect();
        assert_eq!(set.len(), 3, "the three reasons must be distinct messages");
    }

    /// Run `f` under a thread-local capturing subscriber and return the `message`
    /// of every event it emitted. Thread-local (`with_default`), so it is
    /// parallel-safe with the rest of the suite.
    fn capture_messages(f: impl FnOnce()) -> Vec<String> {
        use std::sync::{Arc, Mutex};
        use tracing::field::{Field, Visit};
        use tracing::subscriber::with_default;
        use tracing_subscriber::layer::{Context, Layer};
        use tracing_subscriber::prelude::*;

        #[derive(Default)]
        struct MsgVisitor(Arc<Mutex<Vec<String>>>);
        impl Visit for MsgVisitor {
            fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
                if field.name() == "message" {
                    self.0.lock().unwrap().push(format!("{value:?}"));
                }
            }
        }
        struct CaptureLayer(Arc<Mutex<Vec<String>>>);
        impl<S: tracing::Subscriber> Layer<S> for CaptureLayer {
            fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
                event.record(&mut MsgVisitor(self.0.clone()));
            }
        }

        let captured = Arc::new(Mutex::new(Vec::new()));
        let subscriber = tracing_subscriber::registry().with(CaptureLayer(captured.clone()));
        with_default(subscriber, f);
        let out = captured.lock().unwrap().clone();
        out
    }

    #[test]
    fn nontext_snapshot_emits_its_distinct_reason() {
        // A non-text snapshot must log reason 1 — and only reason 1.
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::non_text_snapshot();
        let msgs = capture_messages(|| {
            insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);
        });
        assert!(
            msgs.iter()
                .any(|m| m.contains(NoRestoreReason::NonTextSnapshot.message())),
            "expected the non-text-snapshot reason, got: {msgs:?}"
        );
        assert!(
            !msgs
                .iter()
                .any(|m| m.contains(NoRestoreReason::BufferChanged.message())),
            "must not also log the buffer-changed reason"
        );
    }

    #[test]
    fn paste_failure_emits_its_distinct_reason() {
        let inserter = FakeInserter::failing_paste();
        let clipboard = FakeClipboard::with_text(PRIOR);
        let msgs = capture_messages(|| {
            insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);
        });
        assert!(
            msgs.iter()
                .any(|m| m.contains(NoRestoreReason::PasteFailed.message())),
            "expected the paste-failed reason, got: {msgs:?}"
        );
    }

    #[test]
    fn buffer_changed_emits_its_distinct_reason() {
        let inserter = FakeInserter::default();
        let clipboard = FakeClipboard::overwritten_before_verify(PRIOR, "чужой текст");
        let msgs = capture_messages(|| {
            insert_transcript(&inserter, &clipboard, TRANSCRIPT, InsertionMode::Paste);
        });
        assert!(
            msgs.iter()
                .any(|m| m.contains(NoRestoreReason::BufferChanged.message())),
            "expected the buffer-changed reason, got: {msgs:?}"
        );
    }

    // A clipboard whose first successful write succeeds and whose second fails —
    // used only to prove a failed *restore* does not downgrade the outcome.
    #[derive(Clone)]
    struct RestoreFailingClipboard {
        inner: std::sync::Arc<std::sync::Mutex<RfcState>>,
    }
    struct RfcState {
        content: Option<String>,
        successful_writes: usize,
    }
    impl RestoreFailingClipboard {
        fn new(prior: &str) -> Self {
            Self {
                inner: std::sync::Arc::new(std::sync::Mutex::new(RfcState {
                    content: Some(prior.to_string()),
                    successful_writes: 0,
                })),
            }
        }
    }
    impl ClipboardAccess for RestoreFailingClipboard {
        fn get_text(&self) -> Result<String, String> {
            self.inner
                .lock()
                .unwrap()
                .content
                .clone()
                .ok_or_else(|| "empty".into())
        }
        fn set_text(&self, text: &str) -> Result<(), String> {
            let mut s = self.inner.lock().unwrap();
            s.successful_writes += 1;
            // First write (transcript) succeeds; second write (restore) fails.
            if s.successful_writes >= 2 {
                return Err("restore write failed".into());
            }
            s.content = Some(text.to_string());
            Ok(())
        }
    }
}
