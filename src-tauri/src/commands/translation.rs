//! Settings, download and installation for the optional dictation translator.
use std::cell::Cell;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{ipc::Channel, State};

use crate::{
    commands::dictation::{
        read_translate_to_english, supports_translation, KEY_TRANSLATE_TO_ENGLISH,
    },
    db::repository,
    i18n,
    state::AppState,
    translation::{self, Error, InstallProgress, Status, Translation},
};

const SETTINGS_ERROR: &str = "Could not save or read translation settings.";
const BUSY: &str = "Another translation component operation is in progress.";
const REQUIRE_READY: &str = "Install the translation model before enabling translation.";

/// Serializes installation, removal and setting changes. Cancellation stays independent.
#[derive(Default)]
pub struct TranslationControls {
    operation: tokio::sync::Mutex<()>,
    cancel: Mutex<Option<Arc<AtomicBool>>>,
}

struct InstallCancellation<'a>(&'a Mutex<Option<Arc<AtomicBool>>>);

impl Drop for InstallCancellation<'_> {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = None;
        }
    }
}

/// Persisted preference and current component readiness.
#[derive(Serialize)]
pub struct TranslationSettings {
    enabled: bool,
    eligible: bool,
    status: Status,
    download_bytes: u64,
    partial_bytes: u64,
}

#[derive(Serialize)]
pub struct DownloadProgress {
    downloaded: u64,
    total: u64,
}
fn message(source: &str) -> String {
    i18n::error(source.into())
}

fn translate_error(error: Error) -> String {
    i18n::error(error.to_string())
}

fn eligible(conn: &rusqlite::Connection) -> Result<bool, String> {
    let speech = super::speech::read_profile(conn, None).map_err(|_| message(SETTINGS_ERROR))?;
    Ok(supports_translation(speech.mode, &speech.language))
}

fn save_preference(conn: &rusqlite::Connection, enabled: bool) -> Result<(), String> {
    repository::set_setting(
        conn,
        KEY_TRANSLATE_TO_ENGLISH,
        if enabled { "true" } else { "false" },
        chrono::Utc::now().timestamp_millis(),
    )
    .map_err(|_| message(SETTINGS_ERROR))?;
    Ok(())
}

/// Drops the retired model choice and preserves translation if Hy-MT3 is installed.
pub(crate) fn upgrade(
    conn: &rusqlite::Connection,
    translation: &Translation,
) -> Result<(), String> {
    let tx = conn
        .unchecked_transaction()
        .map_err(|_| message(SETTINGS_ERROR))?;
    if read_translate_to_english(&tx).map_err(|_| message(SETTINGS_ERROR))?
        && !translation.has_installation().map_err(translate_error)?
    {
        save_preference(&tx, false)?;
    }
    tx.execute(
        "DELETE FROM app_settings WHERE key = ?1",
        ["dictation_translation_model"],
    )
    .map_err(|_| message(SETTINGS_ERROR))?;
    tx.commit().map_err(|_| message(SETTINGS_ERROR))
}

#[tauri::command]
pub async fn get_translation_settings(
    state: State<'_, AppState>,
    translation: State<'_, Translation>,
    controls: State<'_, TranslationControls>,
) -> Result<TranslationSettings, String> {
    let (enabled, eligible) = {
        let conn = state.db.lock().map_err(|_| message(SETTINGS_ERROR))?;
        (
            read_translate_to_english(&conn).map_err(|_| message(SETTINGS_ERROR))?,
            eligible(&conn)?,
        )
    };
    Ok(TranslationSettings {
        enabled,
        eligible,
        status: if controls.operation.try_lock().is_err() {
            Status::Installing
        } else {
            translation.status().await
        },
        download_bytes: translation::download_bytes(),
        partial_bytes: translation.partial_bytes(),
    })
}

#[tauri::command]
pub async fn download_translation(
    state: State<'_, AppState>,
    translation: State<'_, Translation>,
    controls: State<'_, TranslationControls>,
    on_download: Channel<DownloadProgress>,
    on_progress: Channel<InstallProgress>,
) -> Result<(), String> {
    let _operation = controls.operation.try_lock().map_err(|_| message(BUSY))?;
    let cancel = Arc::new(AtomicBool::new(false));
    *controls.cancel.lock().map_err(|_| message(BUSY))? = Some(cancel.clone());
    let _cancellation = InstallCancellation(&controls.cancel);
    let total = translation::download_bytes();
    let last = Cell::new(None::<Instant>);
    let archive = translation
        .download(&cancel, move |downloaded| {
            let now = Instant::now();
            if downloaded == total
                || last
                    .get()
                    .is_none_or(|at| now.duration_since(at) >= Duration::from_millis(100))
            {
                last.set(Some(now));
                let _ = on_download.send(DownloadProgress { downloaded, total });
            }
        })
        .await;
    let archive = match archive {
        Ok(archive) => archive,
        Err(_) if cancel.load(Ordering::Acquire) => return Ok(()),
        Err(error) => return Err(i18n::error(error)),
    };
    finish_install(
        &state,
        translation
            .install_archive(archive, cancel, move |progress| {
                let _ = on_progress.send(progress);
            })
            .await,
    )
}

#[tauri::command]
pub async fn set_translation_enabled(
    enabled: bool,
    state: State<'_, AppState>,
    translation: State<'_, Translation>,
    controls: State<'_, TranslationControls>,
) -> Result<(), String> {
    let _operation = controls.operation.try_lock().map_err(|_| message(BUSY))?;
    if enabled && translation.status().await != Status::Ready {
        return Err(message(REQUIRE_READY));
    }
    let conn = state.db.lock().map_err(|_| message(SETTINGS_ERROR))?;
    if enabled && !eligible(&conn)? {
        return Err(message("Translation requires local Russian dictation."));
    }
    save_preference(&conn, enabled)
}

fn finish_install(state: &AppState, result: Result<(), Error>) -> Result<(), String> {
    match result {
        // A successful install can enable the option only for the current local RU profile.
        Ok(()) => {
            let conn = state.db.lock().map_err(|_| message(SETTINGS_ERROR))?;
            if eligible(&conn)? {
                save_preference(&conn, true)?;
            }
            Ok(())
        }
        Err(Error::Cancelled) => Ok(()),
        Err(error) => Err(translate_error(error)),
    }
}

#[tauri::command]
pub fn cancel_translation_install(controls: State<'_, TranslationControls>) -> Result<(), String> {
    if let Some(cancel) = controls.cancel.lock().map_err(|_| message(BUSY))?.as_ref() {
        cancel.store(true, Ordering::Release);
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_translation(
    state: State<'_, AppState>,
    translation: State<'_, Translation>,
    controls: State<'_, TranslationControls>,
) -> Result<(), String> {
    let _operation = controls.operation.try_lock().map_err(|_| message(BUSY))?;
    remove_and_disable(&state, &translation).await
}

async fn remove_and_disable(state: &AppState, translation: &Translation) -> Result<(), String> {
    // New sessions stop requesting translation as soon as removal starts.
    {
        let conn = state.db.lock().map_err(|_| message(SETTINGS_ERROR))?;
        save_preference(&conn, false)?;
    }
    translation.remove().await.map_err(translate_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_disables_retired_translation_when_hy_mt3_is_missing() {
        let root = std::env::temp_dir().join(format!(
            "glagol-translation-upgrade-{}",
            uuid::Uuid::new_v4()
        ));
        let old_model = root.join("opus-mt-ct2-4.9.1");
        let old_staging = root.join("opus-mt-ct2-4.9.1.incoming");
        let other = root.join("other");
        for folder in [&old_model, &old_staging, &other] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let conn = crate::db::init_database(&root.join("settings.db")).unwrap();
        save_preference(&conn, true).unwrap();
        repository::set_setting(&conn, "dictation_translation_model", "opus_mt", 1).unwrap();
        let translation = Translation::new(root.clone());
        upgrade(&conn, &translation).unwrap();
        assert!(!read_translate_to_english(&conn).unwrap());
        assert_eq!(
            repository::get_setting(&conn, "dictation_translation_model").unwrap(),
            None
        );
        translation.remove_retired_model().unwrap();
        translation.remove_retired_model().unwrap();
        assert!(!old_model.exists() && !old_staging.exists());
        assert!(other.exists());

        let hy = root.join("hy-mt3-1.8b-q4-k-m");
        std::fs::create_dir(&hy).unwrap();
        save_preference(&conn, true).unwrap();
        upgrade(&conn, &translation).unwrap();
        translation.remove_retired_model().unwrap();
        assert!(read_translate_to_english(&conn).unwrap());
        assert!(hy.exists());
        drop(conn);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn translation_preference_survives_reopening_and_removal_clears_it() {
        let folder = std::env::temp_dir().join(format!(
            "glagol-translation-settings-{}",
            uuid::Uuid::new_v4()
        ));
        let db = folder.join("glagol.db");
        let conn = crate::db::init_database(&db).unwrap();
        assert!(!read_translate_to_english(&conn).unwrap());
        save_preference(&conn, true).unwrap();
        drop(conn);

        let conn = crate::db::init_database(&db).unwrap();
        assert!(read_translate_to_english(&conn).unwrap());
        let state = AppState::new(conn, crate::dictation::RecorderHandle::disconnected());
        let translation = Translation::new(folder.join("dictation_translation"));
        remove_and_disable(&state, &translation).await.unwrap();
        drop(state);

        let conn = crate::db::init_database(&db).unwrap();
        assert!(!read_translate_to_english(&conn).unwrap());
        drop(conn);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
