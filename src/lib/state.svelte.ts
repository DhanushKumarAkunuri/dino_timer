import { listen } from "@tauri-apps/api/event";
import * as ipc from "./ipc";
import type { Participant, SessionState, Settings } from "./types";

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

let session = $state<SessionState>({
  participants: [],
  settings: {
    turn_duration_secs: 300,
    session_duration_secs: 5400,
    break_duration_secs: 300,
    break_interval_secs: 1800,
  },
  phase: "turn",
  current_index: 0,
  elapsed_session_secs: 0,
  remaining_phase_secs: 0,
  running: false,
  next_break_at_secs: 1800,
});

let sessionComplete = $state(false);
let error = $state<string | null>(null);

// ---------------------------------------------------------------------------
// Derived
// ---------------------------------------------------------------------------

export function getCurrentDriver() {
  return session.participants[session.current_index] ?? null;
}

// ---------------------------------------------------------------------------
// Bootstrap — hydrate from Rust and subscribe to tick events
// ---------------------------------------------------------------------------

export async function init() {
  try {
    session = await ipc.getSessionState();
  } catch (e) {
    error = String(e);
  }

  await listen<SessionState>("session_tick", (event) => {
    session = event.payload;
  });

  await listen<void>("session_complete", () => {
    sessionComplete = true;
  });
}

// ---------------------------------------------------------------------------
// Actions — components call these, never ipc directly
// ---------------------------------------------------------------------------

export async function startSession() {
  try {
    await ipc.startSession();
    sessionComplete = false;
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function pauseSession() {
  try {
    await ipc.pauseSession();
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function stopSession() {
  try {
    await ipc.stopSession();
    session = await ipc.getSessionState();
    sessionComplete = false;
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function nextTurn() {
  try {
    session = await ipc.nextTurn();
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function addParticipant(name: string, emoji: string) {
  try {
    session = await ipc.addParticipant(name, emoji);
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function removeParticipant(id: string) {
  try {
    session = await ipc.removeParticipant(id);
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function reorderParticipants(ids: string[]) {
  try {
    session = await ipc.reorderParticipants(ids);
    error = null;
  } catch (e) {
    error = String(e);
  }
}

export async function updateSettings(settings: Settings) {
  try {
    session = await ipc.updateSettings(settings);
    error = null;
  } catch (e) {
    error = String(e);
  }
}

// ---------------------------------------------------------------------------
// Exports — read-only snapshots for components
// ---------------------------------------------------------------------------

export function getSession(): SessionState {
  return session;
}

export function getError(): string | null {
  return error;
}

export function isSessionComplete(): boolean {
  return sessionComplete;
}
