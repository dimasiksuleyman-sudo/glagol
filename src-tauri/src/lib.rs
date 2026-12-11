use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

// Optional local TTS; separate from dictation.
pub mod tts;

// Speech-to-text (STT) client for the Dictation feature (Sprint 6).
pub mod stt;
pub mod translation;

// Text processing utilities (chunking, future: preprocessing).
pub mod text;

// Audio utilities (WAV chunk concatenation).
pub mod audio;

// Secrets storage via OS-native credential manager.
pub mod secrets;

// Local SQLite database (connection management, migrations, repository).
pub mod db;

// Filesystem path resolution helpers (audio cache root, database path).
pub mod paths;

// File parsers for the Synthesize page file picker (TXT/MD/DOCX/PDF).
pub mod parser;

// Library backup/restore via zip archive (Sprint 5c).
pub mod backup;

// Structured-logging subscriber installation (Sprint 6 PR3.1).
pub mod logging;

// Performance diagnostics: hardware facts and timings only (0.6.2).
pub mod diagnostics;

// Shared Tauri application state.
pub mod i18n;

pub fn moonshine_worker_entry() -> Option<i32> {
    stt::moonshine::child_entry()
}
pub fn onnx_worker_entry() -> Option<i32> {
    stt::local::onnx::child_entry()
}
/// Hidden Qwen3-TTS worker mode of the same executable (`--qwen-worker`).
pub fn qwen_worker_entry() -> Option<i32> {
    tts::qwen::child_entry()
}
pub mod preferences;
pub mod state;

// Dictation microphone recorder (Sprint 6 PR2): capture → 16 kHz mono S16LE.
pub mod dictation;
/// Glagol as a recognition server for other computers in the LAN.
pub mod lan_server;

// Tauri commands exposed to the frontend.
pub mod commands;

/// Broadcast event name for microphone RMS levels (D11). Kept in lock-step with
/// `DICTATION_LEVEL_EVENT` in `src/lib/tauri.ts`. Emitted at ~20 Hz while
/// recording; the overlay (PR3) subscribes. kebab-case per project convention
/// (`synthesis-completed`, `backup-progress`).
const DICTATION_LEVEL_EVENT: &str = "dictation-level";

/// Payload of the [`DICTATION_LEVEL_EVENT`] broadcast: one linear RMS value in
/// `0.0..=1.0`. Scaling/smoothing is the overlay's job (D6/D11).
#[derive(Clone, serde::Serialize)]
struct LevelPayload {
    level: f32,
}

/// Emit RMS levels as a Tauri broadcast. `AppHandle` is `Clone + Send + Sync +
/// 'static`, so it satisfies [`dictation::LevelSink`] directly and can be moved
/// onto the recorder thread. We use `app.emit()` (broadcast), not
/// `ipc::Channel`, because the level consumer is a separate overlay window that
/// never `invoke`s — there is no call to bind a channel to (see the PR body).
impl dictation::LevelSink for tauri::AppHandle {
    fn level(&self, rms: f32) {
        let _ = self.emit(DICTATION_LEVEL_EVENT, LevelPayload { level: rms });
    }
}

/// Emit dictation state-machine transitions (D7) as a `dictation-state`
/// broadcast. `AppHandle` is the production [`dictation::pipeline::DictationEmitter`];
/// the overlay window `listen()`s and drives the pill. Broadcast (not
/// `ipc::Channel`) for the same reason as the level meter: the consumer is a
/// separate window that never `invoke`s, so there is no channel to bind.
impl dictation::pipeline::DictationEmitter for tauri::AppHandle {
    fn emit_state(&self, state: dictation::pipeline::DictationState) {
        let state = match state {
            dictation::pipeline::DictationState::Error { message } => {
                dictation::pipeline::DictationState::Error {
                    message: i18n::error(message),
                }
            }
            other => other,
        };
        // The tray and overlay share the same readiness signal. Opening a
        // stream alone is not evidence that the microphone is capturing audio.
        dictation::session::set_tray_recording(
            self,
            matches!(state, dictation::pipeline::DictationState::Recording),
        );
        // A pill window rebuilt mid-dictation (GL-006) asks for this state.
        dictation::session::remember_overlay_state(&state);
        let _ = self.emit(dictation::pipeline::DICTATION_STATE_EVENT, state);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let startup_metrics = commands::metrics::StartupMetrics::new();
    tauri::Builder::default()
        // Single-instance lock (v0.2.1). MUST be registered FIRST so it runs
        // before `global-shortcut` (and every other plugin) can act: a second
        // launch has to be intercepted *before* it tries to grab the process-
        // global hotkey, or it steals the combo from the copy the user is
        // already using. The callback runs inside the ORIGINAL, already-running
        // process (the second one exits) — so it brings the existing window
        // forward from the tray rather than starting anything new (D2). argv/cwd
        // are unused: Glagol takes no file arguments.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            dictation::session::show_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        // In-app updates (0.6.0): used from Rust commands only, no webview permissions.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(commands::updates::PendingUpdate::default())
        .plugin(tauri_plugin_dialog::init())
        // Global push-to-talk hotkey (Sprint 6 PR3). One handler dispatches the
        // single registered shortcut's Pressed/Released to the dictation session
        // (D3/D4). Registered from Rust in `setup`; the webview binds nothing.
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    dictation::session::handle_shortcut(app, event.state);
                })
                .build(),
        )
        .setup(move |app| {
            // Install the tracing subscriber first so every `tracing::*!` call
            // from here on is actually recorded (Sprint 6 PR3.1). In release the
            // returned WorkerGuard must outlive the process or the rolling-file
            // writer stops flushing (D-L4) — it is parked in AppState below.
            let log_guard = crate::logging::init_tracing(app.handle());
            app.manage(startup_metrics);

            // Resolve the database path and eagerly initialise the connection.
            // Failure here is fatal: silently continuing with a broken DB would
            // corrupt every subsequent write.
            let db_path = crate::paths::database_path(app.handle())?;
            let existing_database = db_path.exists();
            let conn = crate::db::init_database(&db_path)?;
            preferences::initialize(&conn, existing_database)?;
            let startup_preferences = preferences::get(&conn)?;
            preferences::activate(startup_preferences.ui_language);
            preferences::activate_tts(startup_preferences.tts_enabled);
            diagnostics::load(&conn)?;
            diagnostics::log_system();
            tracing::info!(
                tts_enabled = startup_preferences.tts_enabled,
                "text to speech switch at startup"
            );

            // Ensure the audio cache directory exists. Synthesis writes
            // straight into it without a per-call mkdir, so the directory
            // must be present before the first synthesis command lands.
            let audio_root = crate::paths::audio_cache_root(app.handle())?;
            std::fs::create_dir_all(&audio_root)
                .map_err(|e| format!("Failed to create audio cache directory: {e}"))?;

            // Spawn the dedicated recorder thread (Sprint 6 PR2). `CpalSource`
            // is built on the recorder thread itself (the factory closure) — its
            // `cpal::Stream` is not `Send` on WASAPI and must never cross a
            // thread boundary. The `AppHandle` is the level sink. No stream is
            // opened until a `Start` arrives, so this is idle (≈0% CPU) at rest.
            let recorder = crate::dictation::recorder::spawn_recorder(
                crate::dictation::recorder::CpalSource::new,
                app.handle().clone(),
            );

            app.manage(state::AppState::new(conn, recorder));
            let engine_options = {
                let state = app.state::<state::AppState>();
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                stt::local::EngineOptions::read(&conn)?
            };
            let local_models =
                stt::local::LocalModels::new(paths::local_models_root(app.handle())?);
            local_models.set_options(engine_options);
            tracing::info!(
                device = ?engine_options.device,
                threads = engine_options.threads,
                "local STT engine options at startup"
            );
            let local_models = std::sync::Arc::new(local_models);
            local_models.start_onnx_idle_task();
            app.manage(local_models.clone());
            let translator = translation::Translation::new(paths::translation_root(app.handle())?);
            {
                let state = app.state::<state::AppState>();
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                if let Err(error) = commands::translation::upgrade(&conn, &translator) {
                    tracing::warn!(%error, "could not update translation settings");
                }
            }
            if let Err(error) = translator.remove_retired_model() {
                tracing::warn!(%error, "could not clean up retired translation files");
            }
            app.manage(translator);
            app.manage(commands::translation::TranslationControls::default());
            app.manage(commands::lan_server::LanServerState::default());
            // Learn the graphics card for the recommendation without loading a
            // model; never while a download or another model operation runs.
            {
                let app = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let Ok(_operation) = local_models.operation.clone().try_lock_owned() else {
                        return;
                    };
                    let started = std::time::Instant::now();
                    let models = local_models.clone();
                    match tauri::async_runtime::spawn_blocking(move || models.probe_hardware()).await {
                        Ok(Ok(true)) => {
                            tracing::info!(
                                elapsed_ms = started.elapsed().as_millis() as u64,
                                gpu = stt::local::discrete_gpu_name().unwrap_or_default(),
                                avx2 = diagnostics::has_avx2(),
                                "local STT hardware probe"
                            );
                            let _ = app.emit("local-models-changed", ());
                        }
                        Ok(Ok(false)) => {}
                        Ok(Err(_)) | Err(_) => {
                            tracing::warn!("local STT hardware probe failed; recommendation uses the processor only")
                        }
                    }
                });
            }

            let silero = std::sync::Arc::new(tts::silero::Silero::new(paths::tts_models_root(
                app.handle(),
            )?));
            app.manage(tts::silero::models::Models::new(silero.clone()));
            app.manage(silero);
            tts::silero::Silero::verification_task(app.handle().clone());
            tts::silero::Silero::idle_task(app.handle().clone());
            app.state::<std::sync::Arc<stt::local::LocalModels>>()
                .moonshine
                .idle_task();
            let cleanup_marker = db_path.with_file_name("legacy-tts-key-cleaned");
            tauri::async_runtime::spawn_blocking(move || {
                if !cleanup_marker.exists() {
                    if secrets::keyring::cleanup_legacy_tts_key().is_err() {
                        tracing::warn!(
                            "legacy TTS credential cleanup failed; retry on next startup"
                        );
                    } else if std::fs::write(cleanup_marker, b"1").is_err() {
                        tracing::warn!("legacy TTS cleanup marker could not be saved");
                    }
                }
            });

            // Park the log-flush guard for the process lifetime (D-L4).
            app.state::<state::AppState>().set_log_guard(log_guard);

            // ── Dictation surface (Sprint 6 PR3) ──────────────────────────
            //
            // Create the overlay window once, hidden (D5), and rebuild it after
            // the system resumes from sleep (WebView2 can stop rendering it).
            dictation::session::build_overlay(app.handle(), dictation::session::OVERLAY_LABEL)?;
            dictation::session::spawn_resume_watch(app.handle().clone());

            // System tray with the idle icon + «Показать / Выход» menu (D11).
            dictation::session::build_tray(app.handle())?;

            // Register the global push-to-talk hotkey (D3/D7). Prefer the user's
            // saved hotkey (falls back to the default if unset or unparseable) so
            // a hotkey changed via Settings persists across restarts. A failure
            // here (some other app already owns the combo) is logged, not fatal —
            // the rest of Glagol (TTS) must still run.
            let hotkey = {
                let state = app.state::<state::AppState>();
                let conn = state
                    .db
                    .lock()
                    .expect("db mutex poisoned during startup hotkey read");
                commands::dictation::startup_hotkey(&conn)
            };
            if let Err(e) = app.global_shortcut().register(hotkey) {
                tracing::warn!("failed to register dictation hotkey {hotkey:?}: {e}");
            }
            // Ctrl+Win works alongside the hotkey when the user turned it on.
            let ctrl_win = {
                let state = app.state::<state::AppState>();
                let conn = state
                    .db
                    .lock()
                    .expect("db mutex poisoned during startup Ctrl+Win read");
                commands::dictation::read_ctrl_win(&conn).unwrap_or(false)
            };
            if ctrl_win {
                dictation::session::apply_ctrl_win(app.handle(), true);
            }

            // Close-to-tray (D12): intercept the main window's close so the
            // hotkey keeps working after the user "closes" the window.
            if let Some(main) = app.get_webview_window("main") {
                let handle = app.handle().clone();
                main.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        dictation::session::hide_main_to_tray(&handle);
                    }
                });
            }

            // Serve recognition to other computers when the user turned it on.
            commands::lan_server::start_at_launch(app.handle());
            commands::speech_model_check::start_at_launch(app.handle());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::updates::get_update_settings,
            commands::updates::set_update_auto_check,
            commands::updates::mark_update_reminder_shown,
            commands::updates::check_for_update,
            commands::updates::install_update,
            commands::tips::help_tips,
            commands::tips::present_help_tip,
            commands::preferences::get_preferences,
            commands::preferences::set_ui_language,
            commands::preferences::migrate_legacy_voice,
            commands::preferences::complete_onboarding,
            commands::preferences::set_tts_preference,
            commands::preferences::set_tts_engine,
            commands::preferences::set_tts_strip_brackets,
            commands::preferences::set_stt_preference,
            commands::preferences::is_dictating,
            commands::preferences::set_tts_enabled,
            dictation::session::report_overlay_event,
            dictation::session::hide_overlay,
            dictation::session::overlay_state,
            commands::lan_server::get_lan_server,
            commands::lan_server::set_lan_server_enabled,
            commands::lan_server::set_lan_server_port,
            commands::lan_server::set_lan_server_keep_awake,
            commands::lan_server::lan_server_connection_code,
            commands::lan_server::regenerate_lan_server_key,
            commands::lan_server::inspect_lan_connection_code,
            commands::pronunciations::list_pronunciations,
            commands::pronunciations::save_pronunciation,
            commands::pronunciations::delete_pronunciation,
            commands::pronunciations::export_pronunciations,
            commands::pronunciations::import_pronunciations,
            commands::pronunciations::preview_normalized,
            commands::ai_normalization::get_ai_normalization_settings,
            commands::ai_normalization::save_ai_normalization_settings,
            commands::ai_normalization::test_ai_normalization,
            commands::ai_normalization::list_ai_models,
            commands::ai_normalization::preview_document_normalization,
            commands::diagnostics::get_diagnostics_settings,
            commands::diagnostics::set_detailed_logging,
            commands::diagnostics::open_log_folder,
            commands::metrics::report_ui_ready,
            commands::synthesize::synthesize_document,
            commands::tts::tts_status,
            commands::tts::prepare_tts,
            commands::tts::install_tts,
            commands::tts::cancel_tts,
            commands::tts::remove_tts,
            commands::tts::preview_tts,
            commands::storage::get_audio_path,
            commands::storage::export_audio,
            commands::storage::list_documents,
            commands::storage::delete_document,
            commands::storage::update_document_title,
            commands::file::read_and_parse_file,
            commands::backup::create_backup,
            commands::backup::validate_backup,
            commands::backup::restore_backup,
            commands::backup::relaunch_app,
            commands::dictation::get_stt_settings,
            commands::speech::get_speech_settings,
            commands::speech::list_server_speech_models,
            commands::speech::save_speech_settings,
            commands::speech::test_speech_settings,
            commands::speech_model_check::check_saved_speech_model,
            commands::speech::delete_speech_key,
            stt::local::local_models_status,
            stt::local::local_engine_state,
            stt::local::set_local_engine_options,
            stt::local::download_local_model,
            stt::local::cancel_model_download,
            stt::local::remove_local_model,
            commands::dictation::save_stt_settings,
            commands::dictation::set_stt_key,
            commands::dictation::delete_stt_key,
            commands::dictation::has_stt_key,
            commands::dictation::test_stt_key,
            commands::dictation::list_audio_input_devices,
            commands::dictation::get_dictation_settings,
            commands::translation::get_translation_settings,
            commands::translation::set_translation_enabled,
            commands::translation::download_translation,
            commands::translation::cancel_translation_install,
            commands::translation::remove_translation,
            commands::dictation::set_dictation_setting,
            commands::dictation::set_dictation_hotkey,
            commands::dictation::list_dictations,
            commands::dictation::clear_dictation_history,
            commands::dictation::get_recognitions_minutes,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            // Drain and stop the recorder thread on exit so it is not left as a
            // detached zombie (D2/lib.rs). Best-effort — the process is leaving.
            if let tauri::RunEvent::Exit = event {
                app_handle.state::<state::AppState>().recorder.shutdown();
                let models = app_handle.state::<tts::silero::models::Models>();
                for model in models.all() {
                    model.stop();
                }
            }
        });
}
