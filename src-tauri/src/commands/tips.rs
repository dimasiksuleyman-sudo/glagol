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
    // Topics presented in the current rotation, most recent last.
    shown: Vec<String>,
    opening: Option<String>,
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

/// Reserve the card before returning it to the main window. Repeated requests
/// in one opening (navigation or React remounts) reuse the same selection.
#[tauri::command]
pub fn present_help_tip(
    state: tauri::State<'_, AppState>,
    legacy: Option<TipsState>,
    candidates: Vec<String>,
    opening: String,
) -> Result<Option<String>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    present(
        &conn,
        legacy,
        &candidates,
        &opening,
        chrono::Utc::now().timestamp_millis(),
    )
    .map_err(|e| e.to_string())
}

fn present(
    conn: &Connection,
    legacy: Option<TipsState>,
    candidates: &[String],
    opening: &str,
    now: i64,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let mut tips = apply(conn, legacy, None)?;
    if tips.disabled {
        return Ok(None);
    }
    const DAY: i64 = 86_400_000;
    if let Some(last) = tips.last_dismissed_at {
        let first_month = tips
            .first_dismissed_at
            .is_none_or(|first| now.saturating_sub(first) < 30 * DAY);
        if now.saturating_sub(last) < (if first_month { 7 } else { 30 }) * DAY {
            return Ok(None);
        }
    }

    let eligible: Vec<_> = candidates
        .iter()
        .filter(|id| !tips.seen.contains(*id))
        .collect();
    let previous = tips.shown.last();
    if tips.opening.as_deref() == Some(opening) && previous.is_some_and(|id| eligible.contains(&id))
    {
        return Ok(previous.cloned());
    }
    let mut remaining: Vec<_> = eligible
        .iter()
        .copied()
        .filter(|id| !tips.shown.contains(id))
        .collect();
    if remaining.is_empty() {
        remaining = eligible
            .into_iter()
            .filter(|id| Some(*id) != previous)
            .collect();
        if remaining.is_empty() {
            return Ok(None);
        }
        tips.shown.clear();
    }

    let next = remaining[fastrand::usize(..remaining.len())].clone();
    tips.shown.push(next.clone());
    tips.opening = Some(opening.to_owned());
    repository::set_setting(conn, KEY, &serde_json::to_string(&tips)?, now)?;
    Ok(Some(next))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopening_rotates_without_a_click_and_routes_reuse_the_current_tip() {
        let path =
            std::env::temp_dir().join(format!("glagol-rotation-{}.db", uuid::Uuid::new_v4()));
        let topics = [
            "speed".to_owned(),
            "history".to_owned(),
            "microphone".to_owned(),
            "updates".to_owned(),
        ];
        let conn = crate::db::init_database(&path).unwrap();
        // A real 0.9.2 record has no rotation fields.
        repository::set_setting(&conn, KEY, r#"{"disabled":false,"seen":["updates"]}"#, 0).unwrap();
        drop(conn);
        let mut previous = None;
        for round in 0..4 {
            let mut shown = BTreeSet::new();
            for opening in 0..3 {
                let opening = format!("{round}-{opening}");
                let conn = crate::db::init_database(&path).unwrap();
                let tip = present(&conn, None, &topics, &opening, 123)
                    .unwrap()
                    .unwrap();
                assert_ne!(tip, "updates");
                assert_ne!(Some(&tip), previous.as_ref());
                assert_eq!(
                    present(&conn, None, &topics, &opening, 123)
                        .unwrap()
                        .as_ref(),
                    Some(&tip)
                );
                assert!(shown.insert(tip.clone()));
                previous = Some(tip);
            }
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn lone_topic_does_not_repeat_and_dismissal_still_controls_the_schedule() {
        let conn = crate::db::test_connection();
        let speed = "speed".to_owned();
        let one = std::slice::from_ref(&speed);
        let now = chrono::Utc::now().timestamp_millis();
        assert_eq!(
            present(&conn, None, one, "launch", now).unwrap().as_ref(),
            Some(&speed)
        );
        assert_eq!(present(&conn, None, one, "tray", now).unwrap(), None);
        let two = [speed.clone(), "history".to_owned()];
        assert_eq!(
            present(&conn, None, &two, "tray", now).unwrap().as_deref(),
            Some("history")
        );
        apply(
            &conn,
            None,
            Some(TipAction::Dismiss {
                id: "history".into(),
                disable: false,
            }),
        )
        .unwrap();
        assert_eq!(present(&conn, None, &two, "next", now).unwrap(), None);
        let later = now + 8 * 86_400_000;
        assert_eq!(
            present(&conn, None, &two, "next", later).unwrap().as_ref(),
            Some(&speed)
        );
        apply(&conn, None, Some(TipAction::SetEnabled { enabled: false })).unwrap();
        assert_eq!(present(&conn, None, &two, "disabled", later).unwrap(), None);
    }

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
