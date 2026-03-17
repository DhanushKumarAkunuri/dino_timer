use crate::types::{SessionState, TimerPhase};

/// Advance state by one second. Returns true if the session has ended.
pub fn tick(state: &mut SessionState) -> bool {
    if !state.running {
        return false;
    }

    state.elapsed_session_secs = state.elapsed_session_secs.saturating_add(1);

    // Check session end
    if state.elapsed_session_secs >= state.settings.session_duration_secs {
        state.running = false;
        state.remaining_phase_secs = 0;
        return true;
    }

    if state.remaining_phase_secs > 0 {
        state.remaining_phase_secs -= 1;
    }

    // Phase transition when countdown hits zero
    if state.remaining_phase_secs == 0 {
        match state.phase {
            TimerPhase::Turn => {
                if state.elapsed_session_secs >= state.next_break_at_secs {
                    start_break(state);
                } else {
                    advance_turn(state);
                }
            }
            TimerPhase::Break => {
                end_break(state);
            }
        }
    }

    false
}

/// Skip immediately to the next participant's turn.
pub fn next_turn(state: &mut SessionState) {
    advance_turn(state);
}

fn advance_turn(state: &mut SessionState) {
    if state.participants.is_empty() {
        return;
    }
    state.current_index = (state.current_index + 1) % state.participants.len();
    state.phase = TimerPhase::Turn;
    state.remaining_phase_secs = state.settings.turn_duration_secs;
}

fn start_break(state: &mut SessionState) {
    state.phase = TimerPhase::Break;
    state.remaining_phase_secs = state.settings.break_duration_secs;
    state.next_break_at_secs = state
        .elapsed_session_secs
        .saturating_add(state.settings.break_interval_secs);
}

fn end_break(state: &mut SessionState) {
    advance_turn(state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Participant, Settings};

    fn make_state_with_participants(n: usize) -> SessionState {
        let mut state = SessionState::new();
        state.settings = Settings {
            turn_duration_secs: 5,
            session_duration_secs: 200,
            break_duration_secs: 3,
            break_interval_secs: 20,
        };
        for i in 0..n {
            state.participants.push(Participant {
                id: format!("p{}", i),
                name: format!("Person {}", i),
                emoji: "🦕".to_string(),
            });
        }
        state.remaining_phase_secs = state.settings.turn_duration_secs;
        state.next_break_at_secs = state.settings.break_interval_secs;
        state.running = true;
        state
    }

    #[test]
    fn turn_rotation_wraps_around() {
        let mut state = make_state_with_participants(3);
        assert_eq!(state.current_index, 0);
        next_turn(&mut state);
        assert_eq!(state.current_index, 1);
        next_turn(&mut state);
        assert_eq!(state.current_index, 2);
        next_turn(&mut state);
        assert_eq!(state.current_index, 0);
    }

    #[test]
    fn tick_advances_turn_when_countdown_ends() {
        let mut state = make_state_with_participants(2);
        state.remaining_phase_secs = 1;
        tick(&mut state);
        assert_eq!(state.current_index, 1);
        assert_eq!(state.remaining_phase_secs, state.settings.turn_duration_secs);
        assert_eq!(state.phase, TimerPhase::Turn);
    }

    #[test]
    fn break_injected_at_interval() {
        let mut state = make_state_with_participants(2);
        state.elapsed_session_secs = state.settings.break_interval_secs - 1;
        state.next_break_at_secs = state.settings.break_interval_secs;
        state.remaining_phase_secs = 1;
        tick(&mut state);
        assert_eq!(state.phase, TimerPhase::Break);
        assert_eq!(state.remaining_phase_secs, state.settings.break_duration_secs);
    }

    #[test]
    fn break_ends_and_resumes_next_turn() {
        let mut state = make_state_with_participants(2);
        state.phase = TimerPhase::Break;
        state.remaining_phase_secs = 1;
        tick(&mut state);
        assert_eq!(state.phase, TimerPhase::Turn);
        assert_eq!(state.current_index, 1);
    }

    #[test]
    fn session_ends_when_duration_exceeded() {
        let mut state = make_state_with_participants(2);
        state.elapsed_session_secs = state.settings.session_duration_secs - 1;
        state.remaining_phase_secs = 10;
        let ended = tick(&mut state);
        assert!(ended);
        assert!(!state.running);
    }

    #[test]
    fn manual_next_resets_countdown() {
        let mut state = make_state_with_participants(3);
        state.remaining_phase_secs = 999;
        next_turn(&mut state);
        assert_eq!(state.remaining_phase_secs, state.settings.turn_duration_secs);
        assert_eq!(state.current_index, 1);
    }

    #[test]
    fn saturating_add_does_not_overflow() {
        let mut state = make_state_with_participants(2);
        state.elapsed_session_secs = u64::MAX - 1;
        state.settings.session_duration_secs = u64::MAX;
        state.remaining_phase_secs = 10;
        // Should not panic
        tick(&mut state);
    }
}
