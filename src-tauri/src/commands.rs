use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::session;
use crate::types::{Participant, SessionState, Settings};

pub type SessionStore = Arc<Mutex<SessionState>>;

#[tauri::command]
pub fn get_session_state(store: State<SessionStore>) -> Result<SessionState, String> {
    let state = store.lock().map_err(|e| e.to_string())?;
    Ok(state.clone())
}

#[tauri::command]
pub fn start_session(store: State<SessionStore>) -> Result<(), String> {
    let mut state = store.lock().map_err(|e| e.to_string())?;

    if state.participants.is_empty() {
        return Err("Cannot start session with no participants.".to_string());
    }
    if state.running {
        return Ok(()); // idempotent
    }

    // Fresh start: reset countdown to current turn duration
    if state.remaining_phase_secs == 0 {
        state.remaining_phase_secs = state.settings.turn_duration_secs;
    }

    state.running = true;
    Ok(())
}

#[tauri::command]
pub fn pause_session(store: State<SessionStore>) -> Result<(), String> {
    let mut state = store.lock().map_err(|e| e.to_string())?;
    state.running = false;
    Ok(())
}

#[tauri::command]
pub fn stop_session(store: State<SessionStore>) -> Result<(), String> {
    let mut state = store.lock().map_err(|e| e.to_string())?;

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
    let mut state = store.lock().map_err(|e| e.to_string())?;
    session::next_turn(&mut state);
    Ok(state.clone())
}

#[tauri::command]
pub fn add_participant(
    name: String,
    emoji: String,
    store: State<SessionStore>,
) -> Result<SessionState, String> {
    if name.trim().is_empty() {
        return Err("Participant name cannot be empty.".to_string());
    }

    let mut state = store.lock().map_err(|e| e.to_string())?;
    state.participants.push(Participant {
        id: Uuid::new_v4().to_string(),
        name: name.trim().to_string(),
        emoji,
    });
    Ok(state.clone())
}

#[tauri::command]
pub fn remove_participant(id: String, store: State<SessionStore>) -> Result<SessionState, String> {
    let mut state = store.lock().map_err(|e| e.to_string())?;
    let before = state.participants.len();
    state.participants.retain(|p| p.id != id);

    if state.participants.len() == before {
        return Err(format!("Participant '{}' not found.", id));
    }

    // Clamp index in case we removed the current or a preceding participant
    if !state.participants.is_empty() {
        state.current_index = state.current_index.min(state.participants.len() - 1);
    } else {
        state.current_index = 0;
    }

    Ok(state.clone())
}

#[tauri::command]
pub fn reorder_participants(
    ids: Vec<String>,
    store: State<SessionStore>,
) -> Result<SessionState, String> {
    let mut state = store.lock().map_err(|e| e.to_string())?;

    if ids.len() != state.participants.len() {
        return Err("Reorder list length does not match participants count.".to_string());
    }

    let current_driver_id = state
        .participants
        .get(state.current_index)
        .map(|p| p.id.clone());

    let mut reordered = Vec::with_capacity(ids.len());
    for id in &ids {
        match state.participants.iter().find(|p| &p.id == id) {
            Some(p) => reordered.push(p.clone()),
            None => return Err(format!("Participant '{}' not found.", id)),
        }
    }

    state.participants = reordered;

    // Keep the current driver's position correct after reorder
    if let Some(driver_id) = current_driver_id {
        state.current_index = state
            .participants
            .iter()
            .position(|p| p.id == driver_id)
            .unwrap_or(0);
    }

    Ok(state.clone())
}

#[tauri::command]
pub fn update_settings(
    settings: Settings,
    store: State<SessionStore>,
) -> Result<SessionState, String> {
    if settings.turn_duration_secs == 0 {
        return Err("Turn duration must be greater than zero.".to_string());
    }
    if settings.session_duration_secs == 0 {
        return Err("Session duration must be greater than zero.".to_string());
    }
    if settings.break_interval_secs == 0 {
        return Err("Break interval must be greater than zero.".to_string());
    }

    let mut state = store.lock().map_err(|e| e.to_string())?;
    state.settings = settings;
    // Recalculate next break relative to current elapsed time
    state.next_break_at_secs =
        state.elapsed_session_secs + state.settings.break_interval_secs;
    Ok(state.clone())
}

/// Spawns the background ticker. Must be called once after the app starts.
pub fn spawn_ticker(app: AppHandle, store: SessionStore) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(1));
        loop {
            interval.tick().await;
            let session_ended = {
                let mut state = match store.lock() {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let ended = session::tick(&mut state);
                if state.running || ended {
                    let _ = app.emit("session_tick", state.clone());
                }
                ended
            };
            if session_ended {
                let _ = app.emit("session_complete", ());
            }
        }
    });
}
