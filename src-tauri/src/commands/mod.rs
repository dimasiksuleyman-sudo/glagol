//! Tauri commands exposed to the frontend.
//!
//! All commands return `Result<T, String>` — error types from underlying
//! modules (`KeyringError`, `WavJoinError`, `io::Error`)
//! are converted to plain strings at this boundary because Tauri's IPC
//! layer serializes errors to strings on the JavaScript side anyway.

pub mod ai_normalization;
pub mod backup;
pub mod diagnostics;
pub mod dictation;
pub mod file;
pub mod lan_server;
pub mod metrics;
pub mod preferences;
pub mod pronunciations;
pub mod speech;
pub mod speech_model_check;
pub mod storage;
pub mod synthesize;
pub mod tips;
pub mod translation;
pub mod tts;
pub mod updates;
