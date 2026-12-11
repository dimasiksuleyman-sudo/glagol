//! Persist help card acknowledgements with the other per-profile settings.
use crate::{db::repository, state::AppState};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const KEY: &str = "help_tips";

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TipsState {
    disabled: bool,
    seen: BTreeSet<String>,
    first_dismissed_at: Option<i64>,
    last_dismissed_at: Option<i64>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TipAction {
    Dismiss { id: String, disable: bool },
    SetEnabled { enabled: bool },
}

#[tauri::command]
pub fn help_tips(
    state: tauri::State<'_, AppState>,
    legacy: Option<TipsState>,
    action: Option<TipAction>,
) -> Result<TipsState, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    apply(&conn, legacy, action).map_err(|e| e.to_string())
}

fn apply(
    conn: &Connection,
    legacy: Option<TipsState>,
    action: Option<TipAction>,
) -> Result<TipsState, Box<dyn std::error::Error>> {
    let saved = repository::get_setting(conn, KEY)?;
    let importing = saved.is_none() && legacy.is_some();
    let mut tips: TipsState = match saved {
        Some(json) => serde_json::from_str(&json)?,
        None => legacy.unwrap_or_default(),
    };
    let now = chrono::Utc::now().timestamp_millis();
    match action {
        Some(TipAction::Dismiss { id, disable }) => {
            if tips.seen.insert(id) {
                tips.first_dismissed_at.get_or_insert(now);
                tips.last_dismissed_at = Some(now);
            }
            tips.disabled |= disable;
        }
        Some(TipAction::SetEnabled { enabled }) => tips.disabled = !enabled,
        None if !importing => return Ok(tips),
        None => {}
    }
    repository::set_setting(conn, KEY, &serde_json::to_string(&tips)?, now)?;
    Ok(tips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dismissal_survives_restart_and_stale_webview_history() {
        let path = std::env::temp_dir().join(format!("glagol-tips-{}.db", uuid::Uuid::new_v4()));
        let legacy = || TipsState {
            seen: ["dictate".into()].into(),
            first_dismissed_at: Some(123),
            ..TipsState::default()
        };
        {
            let conn = crate::db::init_database(&path).unwrap();
            apply(&conn, Some(legacy()), None).unwrap();
            apply(
                &conn,
                None,
                Some(TipAction::Dismiss {
                    id: "speed".into(),
                    disable: false,
                }),
            )
            .unwrap();
        }
        {
            let conn = crate::db::init_database(&path).unwrap();
            let tips = apply(&conn, Some(legacy()), None).unwrap();
            assert_eq!(tips.seen, ["dictate".into(), "speed".into()].into());
            assert_eq!(tips.first_dismissed_at, Some(123));
            assert!(tips.last_dismissed_at.is_some());
            assert!(!tips.disabled);

            let tips = apply(
                &conn,
                None,
                Some(TipAction::Dismiss {
                    id: "speed".into(),
                    disable: true,
                }),
            )
            .unwrap();
            assert!(tips.disabled);
            let tips = apply(&conn, None, Some(TipAction::SetEnabled { enabled: true })).unwrap();
            assert!(!tips.disabled);
            assert!(tips.seen.contains("speed"));
        }
        std::fs::remove_file(path).unwrap();
    }
}
