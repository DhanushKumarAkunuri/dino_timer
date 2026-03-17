use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Participant {
    pub id: String,
    pub name: String,
    pub emoji: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub turn_duration_secs: u64,
    pub session_duration_secs: u64,
    pub break_duration_secs: u64,
    pub break_interval_secs: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            turn_duration_secs: 300,      // 5 min per turn
            session_duration_secs: 5400,  // 90 min session
            break_duration_secs: 300,     // 5 min break
            break_interval_secs: 1800,    // break every 30 min
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TimerPhase {
    Turn,
    Break,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionState {
    pub participants: Vec<Participant>,
    pub settings: Settings,
    pub phase: TimerPhase,
    pub current_index: usize,
    pub elapsed_session_secs: u64,
    pub remaining_phase_secs: u64,
    pub running: bool,
    pub next_break_at_secs: u64,
}

impl SessionState {
    pub fn new() -> Self {
        let settings = Settings::default();
        let next_break_at = settings.break_interval_secs;
        Self {
            participants: Vec::new(),
            settings,
            phase: TimerPhase::Turn,
            current_index: 0,
            elapsed_session_secs: 0,
            remaining_phase_secs: 0,
            running: false,
            next_break_at_secs: next_break_at,
        }
    }
}
