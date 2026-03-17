export interface Participant {
  id: string;
  name: string;
  emoji: string;
}

export interface Settings {
  turn_duration_secs: number;
  session_duration_secs: number;
  break_duration_secs: number;
  break_interval_secs: number;
}

export type TimerPhase = "turn" | "break";

export interface SessionState {
  participants: Participant[];
  settings: Settings;
  phase: TimerPhase;
  current_index: number;
  elapsed_session_secs: number;
  remaining_phase_secs: number;
  running: boolean;
  next_break_at_secs: number;
}
