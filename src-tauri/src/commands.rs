use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_store::StoreExt;
use uuid::Uuid;

use crate::session;
use crate::types::{Participant, SessionState, Settings};

pub type SessionStore = Arc<Mutex<SessionState>>;

const MAX_NAME_LENGTH: usize = 32;
const STORE_FILE: &str = "app_data.json";
const KEY_PARTICIPANTS: &str = "participants";
const KEY_SETTINGS: &str = "settings";

fn lock_store<'a>(store: &'a State<'a, SessionStore>) -> Result<std::sync::MutexGuard<'a, SessionState>, String> {
    store.lock().map_err(|_| "Session state unavailable".to_string())
}

/// Persist participants and settings to disk.
pub fn persist(app: &AppHandle, state: &SessionState) -> Result<(), String> {
    let store = app.store(STORE_FILE).map_err(|e| e.to_string())?;
    store.set(KEY_PARTICIPANTS, serde_json::to_value(&state.participants).map_err(|e| e.to_string())?);
    store.set(KEY_SETTINGS, serde_json::to_value(&state.settings).map_err(|e| e.to_string())?);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

/// Load persisted participants and settings into state on startup.
pub fn load(app: &AppHandle, state: &mut SessionState) {
    let Ok(store) = app.store(STORE_FILE) else { return };

    if let Some(val) = store.get(KEY_PARTICIPANTS) {
        if let Ok(participants) = serde_json::from_value(val) {
            state.participants = participants;
        }
    }
    if let Some(val) = store.get(KEY_SETTINGS) {
        if let Ok(settings) = serde_json::from_value::<Settings>(val) {
            state.next_break_at_secs = settings.break_interval_secs;
            state.settings = settings;
        }
    }
}

#[tauri::command]
pub fn get_session_state(store: State<SessionStore>) -> Result<SessionState, String> {
    Ok(lock_store(&store)?.clone())
}

#[tauri::command]
pub fn start_session(store: State<SessionStore>) -> Result<(), String> {
    let mut state = lock_store(&store)?;

    if state.participants.is_empty() {
        return Err("Add at least one participant before starting.".to_string());
    }
    if state.running {
        return Ok(());
    }
    if state.remaining_phase_secs == 0 {
        state.remaining_phase_secs = state.settings.turn_duration_secs;
    }

    state.running = true;
    Ok(())
}

#[tauri::command]
pub fn pause_session(store: State<SessionStore>) -> Result<(), String> {
    lock_store(&store)?.running = false;
    Ok(())
}

#[tauri::command]
pub fn stop_session(store: State<SessionStore>) -> Result<(), String> {
    let mut state = lock_store(&store)?;
    let participants = state.participants.clone();
    let settings = state.settings.clone();
    let next_break_at = settings.break_interval_secs;

    *state = SessionState::new();
    state.participants = participants;
    state.settings = settings;
    state.next_break_at_secs = next_break_at;

    Ok(())
}

#[tauri::command]
pub fn next_turn(store: State<SessionStore>) -> Result<SessionState, String> {
    let mut state = lock_store(&store)?;
    session::next_turn(&mut state);
    Ok(state.clone())
}

#[tauri::command]
pub fn add_participant(
    name: String,
    emoji: String,
    store: State<SessionStore>,
    app: AppHandle,
) -> Result<SessionState, String> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("Name cannot be empty.".to_string());
    }
    if trimmed.len() > MAX_NAME_LENGTH {
        return Err(format!("Name must be {MAX_NAME_LENGTH} characters or fewer."));
    }

    let mut state = lock_store(&store)?;
    state.participants.push(Participant {
        id: Uuid::new_v4().to_string(),
        name: trimmed,
        emoji,
    });
    persist(&app, &state)?;
    Ok(state.clone())
}

#[tauri::command]
pub fn remove_participant(id: String, store: State<SessionStore>, app: AppHandle) -> Result<SessionState, String> {
    let mut state = lock_store(&store)?;
    let before = state.participants.len();
    state.participants.retain(|p| p.id != id);

    if state.participants.len() == before {
        return Err("Participant not found.".to_string());
    }

    if state.participants.is_empty() {
        state.current_index = 0;
        state.running = false;
    } else {
        state.current_index = state.current_index.min(state.participants.len() - 1);
    }

    persist(&app, &state)?;
    Ok(state.clone())
}

#[tauri::command]
pub fn reorder_participants(
    ids: Vec<String>,
    store: State<SessionStore>,
    app: AppHandle,
) -> Result<SessionState, String> {
    let mut state = lock_store(&store)?;

    if ids.len() != state.participants.len() {
        return Err("Participant count mismatch.".to_string());
    }

    let current_driver_id = state
        .participants
        .get(state.current_index)
        .map(|p| p.id.clone());

    let mut reordered = Vec::with_capacity(ids.len());
    for id in &ids {
        let p = state
            .participants
            .iter()
            .find(|p| &p.id == id)
            .ok_or_else(|| "Participant not found.".to_string())?
            .clone();
        reordered.push(p);
    }

    state.participants = reordered;

    if let Some(driver_id) = current_driver_id {
        state.current_index = state
            .participants
            .iter()
            .position(|p| p.id == driver_id)
            .unwrap_or(0);
    }

    persist(&app, &state)?;
    Ok(state.clone())
}

#[tauri::command]
pub fn update_settings(
    settings: Settings,
    store: State<SessionStore>,
    app: AppHandle,
) -> Result<SessionState, String> {
    if settings.turn_duration_secs == 0 {
        return Err("Turn duration must be greater than zero.".to_string());
    }
    if settings.session_duration_secs <= settings.turn_duration_secs {
        return Err("Session must be longer than a single turn.".to_string());
    }
    if settings.break_interval_secs == 0 {
        return Err("Break interval must be greater than zero.".to_string());
    }
    if settings.break_duration_secs == 0 {
        return Err("Break duration must be greater than zero.".to_string());
    }

    let mut state = lock_store(&store)?;
    state.settings = settings;
    state.next_break_at_secs = state
        .elapsed_session_secs
        .saturating_add(state.settings.break_interval_secs);
    persist(&app, &state)?;
    Ok(state.clone())
}

const OVERLAY_LABEL: &str = "overlay";
const MAIN_LABEL: &str = "main";

/// Show the overlay anchored to the bottom-right of the primary monitor.
fn show_overlay(app: &AppHandle) {
    let Some(overlay) = app.get_webview_window(OVERLAY_LABEL) else { return };
    if let Ok(Some(monitor)) = overlay.primary_monitor() {
        let scale = monitor.scale_factor();
        let size = monitor.size();
        let margin = (16.0 * scale) as i32;
        let win_w = (300.0 * scale) as i32;
        let win_h = (100.0 * scale) as i32;
        let x = size.width as i32 - win_w - margin;
        let y = size.height as i32 - win_h - margin;
        let _ = overlay.set_position(tauri::PhysicalPosition::new(x, y));
    }
    let _ = overlay.show();
}

/// Hide the overlay.
fn hide_overlay(app: &AppHandle) {
    if let Some(overlay) = app.get_webview_window(OVERLAY_LABEL) {
        let _ = overlay.hide();
    }
}

#[tauri::command]
pub fn restore_main(app: AppHandle) -> Result<(), String> {
    hide_overlay(&app);
    if let Some(main) = app.get_webview_window(MAIN_LABEL) {
        let _ = main.unminimize();
        let _ = main.set_focus();
    }
    Ok(())
}

/// Spawns the background ticker. Called once on app setup.
pub fn spawn_ticker(app: AppHandle, store: SessionStore) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(1));
        let mut prev_minimized = false;
        let mut prev_index: Option<usize> = None;
        let mut prev_running = false;

        loop {
            interval.tick().await;

            // --- minimize / restore detection ---
            let is_minimized = app
                .get_webview_window(MAIN_LABEL)
                .and_then(|w| w.is_minimized().ok())
                .unwrap_or(false);

            if is_minimized && !prev_minimized {
                show_overlay(&app);
            } else if !is_minimized && prev_minimized {
                hide_overlay(&app);
            }
            prev_minimized = is_minimized;

            // --- tick session state ---
            let (session_ended, turn_changed) = {
                let mut state = match store.lock() {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let ended = session::tick(&mut state);

                let turn_changed = prev_running
                    && state.running
                    && prev_index.is_some()
                    && prev_index != Some(state.current_index);

                if state.running || ended {
                    let _ = app.emit("session_tick", state.clone());
                }

                prev_index = Some(state.current_index);
                prev_running = state.running;

                (ended, turn_changed)
            };

            if session_ended {
                let _ = app.emit("session_complete", ());
            }
            if turn_changed {
                let _ = app.emit("turn_changed", ());
            }
        }
    });
}
