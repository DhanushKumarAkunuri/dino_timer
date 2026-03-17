use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::session;
use crate::types::{Participant, SessionState, Settings};

pub type SessionStore = Arc<Mutex<SessionState>>;

const MAX_NAME_LENGTH: usize = 32;

fn lock_store<'a>(store: &'a State<'a, SessionStore>) -> Result<std::sync::MutexGuard<'a, SessionState>, String> {
    store.lock().map_err(|_| "Session state unavailable".to_string())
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
    Ok(state.clone())
}

#[tauri::command]
pub fn remove_participant(id: String, store: State<SessionStore>) -> Result<SessionState, String> {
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

    Ok(state.clone())
}

#[tauri::command]
pub fn reorder_participants(
    ids: Vec<String>,
    store: State<SessionStore>,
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
    Ok(state.clone())
}

/// Spawns the background ticker. Called once on app setup.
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
