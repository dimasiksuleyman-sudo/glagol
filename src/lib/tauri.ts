import { invoke, Channel } from "@tauri-apps/api/core";

/** Record the first painted main-window frame in the privacy-safe release log. */
export async function reportUiReady(): Promise<void> {
  await invoke("report_ui_ready");
}

/**
 * Progress events emitted by the Rust `synthesize_document` command
 * over a [`tauri::ipc::Channel`].
 *
 * Mirrors the Rust enum tagged with
 * `#[serde(tag = "kind", rename_all = "camelCase")]` in
 * `src-tauri/src/commands/synthesize.rs`. The discriminated union
 * shape lets callers narrow with `switch (event.kind)`.
 */
export type ProgressEvent =
  | { kind: "preparing" }
  | { kind: "normalizing" }
  | { kind: "normalizationFallback" }
  | { kind: "chunked"; total: number }
  | { kind: "synthesizingChunk"; current: number; total: number }
  | { kind: "joining" };

/**
 * Run the full synthesis pipeline (chunker → loop synthesize →
 * wav_join), persist the result into the local library, and resolve
 * with the freshly minted `document_id` (UUID v4).
 *
 * Progress flows through a Tauri `Channel<ProgressEvent>`; the caller
 * receives `Chunked`, then one `SynthesizingChunk` per chunk, and
 * finally `Joining` before resolution.
 *
 * Audio bytes do not cross the IPC boundary — they're written directly
 * to `%LOCALAPPDATA%\<bundle>\audio_cache\{document_id}.wav` by the
 * backend, inside the same transaction that inserts the library row.
 * Use {@link exportAudio} when the user wants a copy at a path they
 * pick themselves.
 */
export async function synthesizeDocument(
  text: string,
  voice: string,
  onProgress: (event: ProgressEvent) => void,
  provider = "silero",
  style: string | null = null,
): Promise<string> {
  const channel = new Channel<ProgressEvent>();
  channel.onmessage = onProgress;
  return await invoke<string>("synthesize_document", {
    text,
    voice,
    onProgress: channel,
    provider,
    style,
  });
}

/**
 * Resolve the absolute filesystem path of a document's cached audio,
 * ready to be handed to the Tauri asset protocol for playback.
 *
 * Rejects with a string error if the document does not exist or its
 * `audio_path` column is `NULL` (Sprint 4 error-row case).
 */
export async function getAudioPath(documentId: string): Promise<string> {
  return await invoke<string>("get_audio_path", { documentId });
}

/**
 * Copy a document's cached audio to `destPath` (typically chosen by
 * the user via `dialog.save()`). Backend uses `fs::copy`, so the
 * original cached file stays in place; this is a pure export, not a
 * move.
 */
export async function exportAudio(documentId: string, destPath: string): Promise<void> {
  await invoke("export_audio", { documentId, destPath });
}

/**
 * A persisted library document. Mirrors `db::repository::DocumentRecord`
 * on the Rust side; serde uses field names as-is (snake_case) so the
 * shape lines up 1:1 over the IPC boundary.
 *
 * Nullable columns are typed `T | null` (not `T | undefined`) because
 * that's what `Option::None` serialises to via serde_json.
 */
export interface DocumentRecord {
  id: string;
  title: string;
  source_type: string;
  char_count: number;
  voice: string;
  provider: string;
  speech_language: "en" | "ru" | null;
  status: string;
  error_message: string | null;
  /** Unix epoch milliseconds. */
  created_at: number;
  /** File name relative to `audio_cache_root`. `null` for status='error' rows (Sprint 4). */
  audio_path: string | null;
  audio_duration_ms: number | null;
}

/**
 * List every persisted document, most recently created first.
 */
export async function listDocuments(): Promise<DocumentRecord[]> {
  return await invoke<DocumentRecord[]>("list_documents");
}

/**
 * Delete a document from the library: removes the DB row and
 * best-effort removes the cached audio file from disk. Resolves
 * even if the file was already missing (Sprint 5 orphan cleanup
 * will handle stragglers).
 */
export async function deleteDocument(documentId: string): Promise<void> {
  await invoke("delete_document", { documentId });
}

/**
 * Rename a document. The title is trimmed at the IPC boundary; an
 * empty / whitespace-only value rejects with «Заголовок не может быть
 * пустым», an unknown document id rejects with «Документ не найден».
 * Both error strings are Russian and suitable for direct toast display.
 */
export async function updateDocumentTitle(documentId: string, title: string): Promise<void> {
  await invoke("update_document_title", { documentId, title });
}

/**
 * Outcome of a successful file parse. Mirrors `parser::ParsedDocument`
 * on the Rust side; serde uses field names as-is (snake_case) so the
 * shape lines up 1:1 over the IPC boundary.
 *
 * `is_scanned_pdf` marks a PDF without a usable text layer. The frontend
 * opens the OCR disclaimer instead of clearing the editor. Partial PDF
 * results include warning details alongside the available text.
 */
export interface ParsedDocument {
  text: string;
  is_scanned_pdf: boolean;
  /** `"txt" | "md" | "docx" | "pdf"` */
  source_format: string;
  pdf_warnings?: { skipped_pages: number; pages_without_text: number; suspect_font: boolean };
}

/**
 * Read a file from disk and parse it according to its extension
 * (TXT/MD/DOCX/PDF). Unknown extensions fall through to a try-all
 * dispatcher (the "Все файлы" escape hatch in the file picker).
 *
 * Two server-side limits are enforced before the parsed content is
 * returned:
 *
 * - **10 MB** file size — rejected pre-parse via `fs::metadata`
 * - **500 000** characters of extracted text — rejected post-parse
 *   via `chars().count()` (Cyrillic counted per letter, not per byte)
 *
 * Failures (file too big, content too long, parse error, missing
 * file) reject with a Russian-language string suitable for direct
 * toast display.
 */
export async function readAndParseFile(path: string): Promise<ParsedDocument> {
  return await invoke<ParsedDocument>("read_and_parse_file", { path });
}

/**
 * Metadata stored inside a Glagol backup `.zip` as `manifest.json`.
 * Mirrors `backup::BackupManifest` on the Rust side — serde uses field
 * names as-is (snake_case) so the shape lines up 1:1 over the IPC
 * boundary.
 *
 * `backup_version` is the on-disk format version; this build of Glagol
 * is `CURRENT_BACKUP_VERSION = 1` (see `src-tauri/src/backup/mod.rs`).
 * Restore refuses archives whose version exceeds the build's supported
 * version.
 */
export interface BackupManifest {
  backup_version: number;
  app_version: string;
  /** ISO 8601 UTC timestamp at backup creation time. */
  created_at: string;
  document_count: number;
  audio_file_count: number;
  total_size_bytes: number;
}

/**
 * Payload of the `backup-progress` and `backup-restore-progress` Tauri
 * events. `current` and `total` are file counts — manifest + db + each
 * audio file for create; db + each audio file for restore.
 */
export interface BackupProgressEvent {
  current: number;
  total: number;
}

/**
 * Channel name for "Создаю резервную копию" progress events. Frontend
 * `listen()`s for the duration of the create-backup modal. Keep this
 * string in lock-step with `BACKUP_PROGRESS_EVENT` in
 * `src-tauri/src/commands/backup.rs`.
 */
export const BACKUP_PROGRESS_EVENT = "backup-progress";

/**
 * Channel name for "Восстанавливаю" progress events. Keep in lock-step
 * with `BACKUP_RESTORE_PROGRESS_EVENT` in Rust.
 */
export const BACKUP_RESTORE_PROGRESS_EVENT = "backup-restore-progress";

/**
 * Create a full backup of the library — `glagol.db` + every cached
 * audio file + a `manifest.json` — into a freshly named zip in
 * `targetFolder`. The filename is generated by the backend
 * (`glagol-backup-YYYY-MM-DD-HHMMSS.zip`); the resolved absolute path
 * of the produced archive is returned so the success toast can show
 * just the filename.
 *
 * Progress events fire on the `BACKUP_PROGRESS_EVENT` channel — one
 * per file processed plus an initial `(0, total)` frame.
 */
export async function createBackup(targetFolder: string): Promise<string> {
  return await invoke<string>("create_backup", { targetFolder });
}

/**
 * Non-destructive pre-check on a candidate backup file. Reads the
 * manifest, validates the schema version + count consistency + that
 * no entry tries to escape the target directory, and returns the
 * parsed manifest so the confirm dialog can show how many documents
 * the archive contains.
 *
 * Rejects with a Russian-language string suitable for direct toast
 * display when the file is not a recognisable Glagol backup.
 */
export async function validateBackup(sourcePath: string): Promise<BackupManifest> {
  return await invoke<BackupManifest>("validate_backup", { sourcePath });
}

/**
 * Destructive restore. Sequence on the backend: re-validate → write a
 * `glagol-pre-restore-…zip` snapshot of the current library in the
 * same folder as `sourcePath` (Sprint 5c D3 Safety Net 2) → wipe
 * existing data → extract archive on top. If the pre-restore snapshot
 * fails the call aborts before any deletion, leaving the user's data
 * untouched.
 *
 * Progress events fire on the `BACKUP_RESTORE_PROGRESS_EVENT`
 * channel. Caller is expected to follow a successful resolution with
 * a `relaunchApp()` call so the next process picks up the freshly
 * extracted `glagol.db` on a clean setup hook.
 */
export async function restoreBackup(sourcePath: string): Promise<void> {
  await invoke("restore_backup", { sourcePath });
}

/**
 * Restart the application. Used by the restore flow to guarantee the
 * next Tauri setup hook opens the freshly extracted `glagol.db` from
 * scratch — the previous process's SQLite connection is replaced
 * along with everything else.
 *
 * Note: control does not return on success — the process is replaced
 * before this Promise can resolve. Implemented with an `invoke`
 * regardless so the type checker treats the call site as a regular
 * Tauri command (no special "may never resolve" semantics needed).
 */
export async function relaunchApp(): Promise<void> {
  await invoke("relaunch_app");
}


/**
 * Non-secret Dictation (STT) provider configuration. Mirrors
 * `commands::dictation::SttSettings` on the Rust side — serde keeps the
 * field names as-is (snake_case) so the shape lines up 1:1 over the IPC
 * boundary, matching the `DocumentRecord` / `UsageInfo` convention.
 *
 * The API key is deliberately NOT part of this shape: it lives in the OS
 * keyring and never crosses IPC on a read. Use {@link hasSttKey} to learn
 * whether a key is stored, {@link setSttKey} to store one.
 */
export type SpeechMode = "local" | "server" | "cloud";
export interface SpeechProfile { mode: SpeechMode; base_url: string; model: string; proxy: string; language: string }
export type SpeechModelAvailability = "available" | "missing" | "unknown" | "failed";
export interface SpeechModelStatus {
  configured: boolean;
  missing: boolean;
  last_result: SpeechModelAvailability | null;
  checked_at: number | null;
}
export interface SpeechSettings {
  profile: SpeechProfile;
  active_mode: SpeechMode;
  key_stored: boolean;
  model_status: SpeechModelStatus;
}
export const SPEECH_MODEL_STATUS_EVENT = "speech-model-status-changed";
export interface LocalModel { id: string; name: string; description: string; language: "en" | "ru"; provider: string; runtime_bytes: number; download_bytes: number; bytes: number; installed: boolean; partial_bytes: number }
export interface ModelProgress { model_id: string; stage: string; downloaded: number; total: number }
export interface LocalModelsStatus { supported: boolean; runtime_bytes: number; runtime_installed: boolean; models: LocalModel[]; progress: ModelProgress | null }
export const getSpeechSettings = (mode?: SpeechMode) => invoke<SpeechSettings>("get_speech_settings", { mode });
export const listServerSpeechModels = (profile: SpeechProfile, apiKey?: string) =>
  invoke<string[]>("list_server_speech_models", { profile, apiKey });
export const saveSpeechSettings = (profile: SpeechProfile, apiKey?: string) => invoke<void>("save_speech_settings", { profile, apiKey });
export const testSpeechSettings = () => invoke<void>("test_speech_settings");
export const checkSavedSpeechModel = (mode: SpeechMode) =>
  invoke<Exclude<SpeechModelAvailability, "failed">>("check_saved_speech_model", { mode });
export const deleteSpeechKey = (mode: SpeechMode) => invoke<void>("delete_speech_key", { mode });
export const localModelsStatus = () => invoke<LocalModelsStatus>("local_models_status");
export const downloadLocalModel = (id: string) => invoke<void>("download_local_model", { id });
export const cancelModelDownload = () => invoke<void>("cancel_model_download");
export const removeLocalModel = (id: string) => invoke<void>("remove_local_model", { id });

export interface TranslationSettings {
  enabled: boolean;
  eligible: boolean;
  status: "missing" | "installing" | "ready" | "repair" | "unavailable";
  download_bytes: number;
  partial_bytes: number;
}

export interface TranslationProgress { stage: "download" | "install"; bytes: number; total: number }

export const getTranslationSettings = () => invoke<TranslationSettings>("get_translation_settings");
export const setTranslationEnabled = (enabled: boolean) => invoke<void>("set_translation_enabled", { enabled });
export const cancelTranslationInstall = () => invoke<void>("cancel_translation_install");
export const removeTranslation = () => invoke<void>("remove_translation");

export function downloadTranslation(onProgress: (progress: TranslationProgress) => void) {
  const onDownload = new Channel<{ downloaded: number; total: number }>();
  onDownload.onmessage = ({ downloaded, total }) => onProgress({ stage: "download", bytes: downloaded, total });
  const onInstall = new Channel<{ copied: number; total: number }>();
  onInstall.onmessage = ({ copied, total }) => onProgress({ stage: "install", bytes: copied, total });
  return invoke<void>("download_translation", { onDownload, onProgress: onInstall });
}
/** Mirrors `EngineOptions`/`EngineState` in `src-tauri/src/stt/local/mod.rs`. */
export type LocalDevice = "cpu" | "gpu";
export interface LocalEngineOptions { device: LocalDevice; threads: number }
export interface LocalRecommendation { model: string; device: LocalDevice; kind: "graphics_card" | "processor" | "slow_processor" }
export interface LocalEngineState { options: LocalEngineOptions; logical_cpus: number; default_threads: number; backend: string | null; gpu_fallback: boolean; gpu_name: string | null; has_avx2: boolean; hardware_known: boolean; recommendation: LocalRecommendation; recent_rtf: number | null }
export const localEngineState = () => invoke<LocalEngineState>("local_engine_state");
/** Saves and, for active Russian local dictation, reopens the model at once. */
export const setLocalEngineOptions = (options: LocalEngineOptions) => invoke<LocalEngineState>("set_local_engine_options", { options });

export interface SttSettings {
  base_url: string;
  model: string;
  /** Empty string when no proxy is configured. */
  proxy: string;
  /** `"ru" | "en" | "auto"`. */
  language: string;
}

/**
 * Read the persisted STT settings, with backend defaults substituted for any
 * key that has never been saved (first run → AITunnel preset).
 */
export async function getSttSettings(): Promise<SttSettings> {
  return await invoke<SttSettings>("get_stt_settings");
}

/**
 * Validate and persist the STT settings. Rejects with a Russian-language
 * string (suitable for a toast) when `baseUrl`/`proxy`/`language` are
 * malformed — external `http://` endpoints, a proxy without a port, an
 * unknown language, etc. Nothing is written unless every field validates.
 */
export async function saveSttSettings(settings: SttSettings): Promise<void> {
  await invoke("save_stt_settings", {
    baseUrl: settings.base_url,
    model: settings.model,
    proxy: settings.proxy,
    language: settings.language,
  });
}

/**
 * Store the STT provider API key in the OS keyring. Resets the backend-side
 * "key validated" flag so the next {@link testSttKey} re-checks. Rejects for
 * an empty/whitespace-only key.
 */
export async function setSttKey(key: string): Promise<void> {
  await invoke("set_stt_key", { key });
}

/**
 * Remove the stored STT API key. Idempotent on the backend — resolves cleanly
 * even if there was nothing to delete (a keyless local server is valid).
 */
export async function deleteSttKey(): Promise<void> {
  await invoke("delete_stt_key");
}

/**
 * Whether an STT API key is currently stored in the keyring. Used to render
 * the key field's «сохранён» / «не задан» hint on mount.
 */
export async function hasSttKey(): Promise<boolean> {
  return await invoke<boolean>("has_stt_key");
}

/**
 * Validate the whole STT chain — key + endpoint + proxy — against the live
 * provider (persist settings first with {@link saveSttSettings}).
 *
 * - `force = false` (mount-time probe): returns immediately if the backend
 *   already validated the key this process lifetime.
 * - `force = true` (the Test button): bypass the cache and hit the provider.
 *   Runs the cheap `GET /models` probe, falling back to a tiny silent
 *   transcription for providers that do not expose `/models`.
 *
 * Rejects with a Russian-language string on any failure (bad key, no balance,
 * unreachable endpoint/proxy, …).
 */
export async function testSttKey(force = false): Promise<void> {
  await invoke("test_stt_key", { force });
}

/**
 * List the names of the system's audio input devices, for the dictation device
 * picker. `[]` on a machine with no microphone. Rejects with a Russian-language
 * string on an enumeration failure.
 *
 * Placed here now (Sprint 6 PR2) to keep `tauri.ts` the single typed IPC point;
 * the consumer — the device picker on the Dictation page — arrives in PR5.
 */
export async function listAudioInputDevices(): Promise<string[]> {
  return await invoke<string[]>("list_audio_input_devices");
}

/**
 * Broadcast event carrying microphone RMS levels while dictation is recording.
 * Payload: `{ level: number }`, a linear RMS in `0..1`. Keep this string in
 * lock-step with `DICTATION_LEVEL_EVENT` in `src-tauri/src/lib.rs`. The overlay
 * `listen()`s for it to drive the live level bars.
 */
export const DICTATION_LEVEL_EVENT = "dictation-level";

/** Payload of {@link DICTATION_LEVEL_EVENT}: one linear RMS value in `0..1`. */
export interface DictationLevelPayload {
  level: number;
}

/**
 * How the recognised text was delivered. Mirrors the Rust `Disposition` enum
 * (`#[serde(rename_all = "camelCase")]` in `src-tauri/src/dictation/pipeline.rs`)
 * — keep in lock-step. `"pasted"` (PR4) means paste events were sent to the
 * active window → «Вставлено»; `"clipboard"` means the text is on the clipboard
 * for a manual Ctrl+V → «Скопировано»; `"discarded"` means nothing was delivered
 * (accidental tap, silent clip, empty transcript) → the pill hides silently.
 */
export type DictationDisposition = "pasted" | "clipboard" | "discarded";

/**
 * The dictation state machine broadcast on {@link DICTATION_STATE_EVENT}.
 * Mirrors the Rust `DictationState` enum tagged with
 * `#[serde(tag = "kind", rename_all = "camelCase")]` in
 * `src-tauri/src/dictation/pipeline.rs` — narrow with `switch (event.kind)`.
 *
 * `done.truncated` is `true` only when the 60 s cap forced finalization, so the
 * pill can surface «обрезано по 60 с» rather than truncating silently.
 */
export type DictationState =
  | { kind: "starting" }
  | { kind: "recording" }
  | { kind: "processing" }
  | { kind: "translating" }
  | { kind: "done"; disposition: DictationDisposition; truncated: boolean }
  | { kind: "error"; message: string };

/**
 * Broadcast event carrying dictation state-machine transitions. Keep in
 * lock-step with `DICTATION_STATE_EVENT` in
 * `src-tauri/src/dictation/pipeline.rs`. The overlay `listen()`s for it and
 * drives the pill content.
 */
export const DICTATION_STATE_EVENT = "dictation-state";

// ── Dictation page (Sprint 6 PR5b) ──────────────────────────────────────

/**
 * Non-secret Dictation-page settings. Mirrors
 * `commands::dictation::DictationSettings` on the Rust side — serde keeps the
 * field names as-is (snake_case) so the shape lines up 1:1 over the IPC
 * boundary, matching the `SttSettings` / `DocumentRecord` convention.
 *
 * The hotkey is deliberately read here but written through {@link setDictationHotkey}
 * (never {@link setDictationSetting}) so the backend's live unregister/register
 * with rollback always runs (PR5a D7).
 */
export interface DictationSettings {
  /** global-shortcut accelerator string, e.g. `"CmdOrCtrl+Shift+Space"`. */
  hotkey: string;
  /** Pinned input-device name; empty string = system default. */
  device: string;
  /** History opt-in (default off). */
  history_enabled: boolean;
  /** STT provider preset name. */
  provider: string;
  /** Recognition model id (shared with the STT settings block). */
  model: string;
  /** `"paste" | "clipboard_only"` — the effective auto-insertion mode. */
  insertion_mode: string;
  /** Remove hesitation sounds («эм», «э-э», "um") before insertion (default on). */
  remove_fillers: boolean;
  /** Also dictate while holding Ctrl+Win (default off). */
  ctrl_win: boolean;
  /** Whether Ctrl+Win dictation exists on this platform (Windows only). */
  ctrl_win_supported: boolean;
}

/**
 * One persisted dictation-history row. Mirrors `db::repository::Dictation` on
 * the Rust side; serde uses field names as-is (snake_case). `status` mirrors the
 * pipeline `Disposition`: `"pasted" | "clipboard" | "error"`. `error_message` is
 * non-null only for `"error"` rows.
 */
export interface Dictation {
  /** SQLite AUTOINCREMENT row id. */
  id: number;
  /** Unix epoch milliseconds. */
  created_at: number;
  duration_ms: number;
  text: string;
  /** `"pasted" | "clipboard" | "error"`. */
  status: string;
  error_message: string | null;
}

/**
 * Read every dictation-page setting, with backend defaults substituted for any
 * key that has never been saved (D3). Cache-first is not applicable here — the
 * settings are plain DB reads, cheap enough to fetch on every mount.
 */
export async function getDictationSettings(): Promise<DictationSettings> {
  return await invoke<DictationSettings>("get_dictation_settings");
}

/**
 * Persist a single dictation-page setting by whitelisted `name`
 * (`stt_insertion_mode`, `dictation_device`, `dictation_history_enabled`, `dictation_remove_fillers`, `dictation_ctrl_win`,
 * `stt_model`, `stt_provider`). The hotkey is **not** settable here — it goes
 * through {@link setDictationHotkey}. Rejects with a Russian-language string on
 * an invalid value or an unknown key; nothing is written unless it validates.
 */
export async function setDictationSetting(name: string, value: string): Promise<void> {
  await invoke("set_dictation_setting", { name, value });
}

/**
 * Change the push-to-talk hotkey (D7). The backend unregisters the old
 * accelerator and registers `hotkey` live; on a conflict (another app owns the
 * combo) it rolls back to the previous hotkey and rejects, so the user is never
 * left with no working hotkey. `hotkey` is a global-shortcut accelerator string
 * (`"Ctrl+Shift+Space"`, `"Alt+Shift+D"`, …). Rejects with a Russian-language
 * string on a malformed accelerator or a registration conflict.
 */
export async function setDictationHotkey(hotkey: string): Promise<void> {
  await invoke("set_dictation_hotkey", { hotkey });
}

/**
 * List dictation-history rows, newest first, capped by `limit`. Returns `[]`
 * when history is disabled even if stale rows survive from a period when it was
 * on — «off» means the UI never surfaces transcripts (D4). The page passes
 * `limit = 10` (the on-disk cap).
 */
export async function listDictations(limit?: number): Promise<Dictation[]> {
  return await invoke<Dictation[]>("list_dictations", { limit: limit ?? null });
}

/**
 * Delete every dictation-history row (the «Очистить историю» button). Turning
 * the history toggle off only stops future writes; this is the explicit,
 * irreversible clear of what was already recorded (D5).
 */
export async function clearDictationHistory(): Promise<void> {
  await invoke("clear_dictation_history");
}

/**
 * Lifetime «Надиктовано всего» figure in whole minutes (D4). Reads the always-on
 * recognition-seconds ledger (independent of the history toggle) and floors to
 * minutes. This is a lifetime total, **not** a per-month counter.
 */
export async function getRecognitionsMinutes(): Promise<number> {
  return await invoke<number>("get_recognitions_minutes");
}

// ── Version and in-app updates (0.6.0) ─────────────────────────────────

export interface UpdateSettings { currentVersion: string; autoCheck: boolean; reminderDue: boolean }
export interface UpdateInfo { version: string; currentVersion: string; notes: string | null; date: string | null }
/** Mirrors `UpdateProgress` in `src-tauri/src/commands/updates.rs`. */
export type UpdateProgress =
  | { kind: "downloading"; downloaded: number; total: number | null }
  | { kind: "installing" };

export const getUpdateSettings = () => invoke<UpdateSettings>("get_update_settings");
export const setUpdateAutoCheck = (enabled: boolean) => invoke<void>("set_update_auto_check", { enabled });
/** Start the 30-day pause before the next startup reminder. */
export const markUpdateReminderShown = () => invoke<void>("mark_update_reminder_shown");
/** `null` means the installed version is the latest. */
export const checkForUpdate = () => invoke<UpdateInfo | null>("check_for_update");
/** Downloads, verifies and installs the update found by the last check; on success the app exits. */
export async function installUpdate(onProgress: (event: UpdateProgress) => void): Promise<void> {
  const channel = new Channel<UpdateProgress>();
  channel.onmessage = onProgress;
  await invoke<void>("install_update", { onProgress: channel });
}

export { Channel };

/** Mirrors `DiagnosticsSettings` in `src-tauri/src/commands/diagnostics.rs`. */
export interface DiagnosticsSettings { detailed: boolean; logDir: string }
export const getDiagnosticsSettings = () => invoke<DiagnosticsSettings>("get_diagnostics_settings");
/** Applies immediately; the log never contains speech, recognized text or keys. */
export const setDetailedLogging = (enabled: boolean) => invoke<DiagnosticsSettings>("set_detailed_logging", { enabled });
export const openLogFolder = () => invoke<void>("open_log_folder");

/** Mirrors `OverlayEvent` in `src-tauri/src/dictation/session.rs` (GL-006 diagnostics). */
export type OverlayEvent = "mounted" | "state_received" | "frame_painted" | "frame_missing" | "hidden" | "script_error";
/** Best-effort: the overlay must never fail because a diagnostic report did. */
export const reportOverlayEvent = (event: OverlayEvent, state?: DictationState["kind"], delayMs?: number) =>
  invoke<void>("report_overlay_event", { event, state: state ?? null, delayMs: delayMs === undefined ? null : Math.round(delayMs) }).catch(() => undefined);
/** Ask Rust to hide this overlay window unless a new dictation already started. */
export const hideOverlay = () => invoke<void>("hide_overlay").catch(() => undefined);
/** Mirrors `lan_server::Status` (counters of a running LAN server). */
export interface LanServerStatus { port: number; requests: number; failures: number; active_clients: number; pending: number }
/** Mirrors `commands::lan_server::LanServerInfo`. */
export interface LanServerInfo {
  supported: boolean;
  enabled: boolean;
  running: boolean;
  port: number;
  keep_awake: boolean;
  address: string | null;
  model_name: string | null;
  model_ready: boolean;
  status: LanServerStatus | null;
  error: string | null;
}
export const getLanServer = () => invoke<LanServerInfo>("get_lan_server");
export const setLanServerEnabled = (enabled: boolean) => invoke<LanServerInfo>("set_lan_server_enabled", { enabled });
export const setLanServerPort = (port: number) => invoke<LanServerInfo>("set_lan_server_port", { port });
export const setLanServerKeepAwake = (enabled: boolean) => invoke<LanServerInfo>("set_lan_server_keep_awake", { enabled });
/** The connection code with the access key; fetched only when the user copies or shows it. */
export const lanServerConnectionCode = () => invoke<string>("lan_server_connection_code");
export const regenerateLanServerKey = () => invoke<LanServerInfo>("regenerate_lan_server_key");
/** Mirrors `commands::lan_server::LanConnection`: a pasted code checked against the server. */
export interface LanConnection { base_url: string; key: string; model: string }
export const inspectLanConnectionCode = (code: string) => invoke<LanConnection>("inspect_lan_connection_code", { code });
/** The running dictation's state for a pill window rebuilt mid-session, or `null` when idle. */
export const overlayState = () => invoke<DictationState | null>("overlay_state").catch(() => null);
/** Mirrors `text::dictionary::Entry`: one pronunciation dictionary row. */
export interface PronunciationEntry {
  id: number | null;
  pattern: string;
  replacement: string;
  language: "ru" | "en" | "any";
  whole_word: boolean;
  case_sensitive: boolean;
  enabled: boolean;
}
export const listPronunciations = () => invoke<PronunciationEntry[]>("list_pronunciations");
export const savePronunciation = (entry: PronunciationEntry) => invoke<PronunciationEntry>("save_pronunciation", { entry });
export const deletePronunciation = (id: number) => invoke<void>("delete_pronunciation", { id });
export const exportPronunciations = (path: string) => invoke<number>("export_pronunciations", { path });
/** Returns [imported, skipped]. */
export const importPronunciations = (path: string) => invoke<[number, number]>("import_pronunciations", { path });
/** How a phrase will be read: the dictionary, then the built-in rules. */
export const previewNormalized = (text: string, language: "ru" | "en") => invoke<string>("preview_normalized", { text, language });

export interface AiNormalizationSettings {
  enabled: boolean;
  /** Any OpenAI-compatible HTTPS base URL, e.g. https://routerai.ru/api/v1. */
  base_url: string;
  model: string;
}

export interface AiNormalizationSettingsView {
  settings: AiNormalizationSettings;
  has_key: boolean;
}

export interface NormalizedDocument {
  text: string;
  fallback: boolean;
}

export const getAiNormalizationSettings = () =>
  invoke<AiNormalizationSettingsView>("get_ai_normalization_settings");
export const saveAiNormalizationSettings = (settings: AiNormalizationSettings, apiKey?: string) =>
  invoke<AiNormalizationSettingsView>("save_ai_normalization_settings", { settings, apiKey });
export const testAiNormalization = () => invoke<void>("test_ai_normalization");
/** Mirrors `commands::ai_normalization::ModelsView`. */
export interface AiModels { models: string[]; suggested: string | null }
/** The endpoint's model list; without `apiKey` the saved key for the same address is used. */
export const listAiModels = (baseUrl: string, apiKey?: string) => invoke<AiModels>("list_ai_models", { baseUrl, apiKey });
export const previewDocumentNormalization = (text: string, language: "ru" | "en") =>
  invoke<NormalizedDocument>("preview_document_normalization", { text, language });
