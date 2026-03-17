mod commands;
mod session;
mod types;

use std::sync::{Arc, Mutex};

use commands::{
    add_participant, get_session_state, next_turn, pause_session, remove_participant,
    reorder_participants, restore_main, start_session, stop_session, update_settings, SessionStore,
};
use types::SessionState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store: SessionStore = Arc::new(Mutex::new(SessionState::new()));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(store.clone())
        .invoke_handler(tauri::generate_handler![
            get_session_state,
            start_session,
            pause_session,
            stop_session,
            next_turn,
            add_participant,
            remove_participant,
            reorder_participants,
            update_settings,
            restore_main,
        ])
        .setup(move |app| {
            // Restore persisted participants and settings
            {
                let mut state = store.lock().expect("failed to lock state");
                commands::load(app.handle(), &mut state);
            }
            commands::spawn_ticker(app.handle().clone(), store.clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
