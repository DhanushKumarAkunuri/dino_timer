import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import * as ipc from "./ipc";
import type { SessionState, Settings } from "./types";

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
let initialized = false;
let unlisteners: UnlistenFn[] = [];

// ---------------------------------------------------------------------------
// Bootstrap
// ---------------------------------------------------------------------------

export async function init(): Promise<() => void> {
  if (initialized) return cleanup;
  initialized = true;

  try {
    session = await ipc.getSessionState();
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }

  const [tickUnlisten, completeUnlisten] = await Promise.all([
    listen<SessionState>("session_tick", (event) => {
      session = event.payload;
    }),
    listen<void>("session_complete", () => {
      sessionComplete = true;
    }),
  ]);

  unlisteners = [tickUnlisten, completeUnlisten];
  return cleanup;
}

function cleanup() {
  unlisteners.forEach((fn) => fn());
  unlisteners = [];
  initialized = false;
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

export async function startSession() {
  try {
    await ipc.startSession();
    sessionComplete = false;
    error = null;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
}

export async function pauseSession() {
  try {
    await ipc.pauseSession();
    error = null;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
}

export async function stopSession() {
  try {
    await ipc.stopSession();
    session = await ipc.getSessionState();
    sessionComplete = false;
    error = null;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
}

export async function nextTurn() {
  try {
    session = await ipc.nextTurn();
    error = null;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
}

export async function addParticipant(name: string, emoji: string): Promise<boolean> {
  try {
    session = await ipc.addParticipant(name, emoji);
    error = null;
    return true;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
    return false;
  }
}

export async function removeParticipant(id: string) {
  try {
    session = await ipc.removeParticipant(id);
    error = null;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
}

export async function reorderParticipants(ids: string[]) {
  try {
    session = await ipc.reorderParticipants(ids);
    error = null;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
}

export async function updateSettings(settings: Settings): Promise<boolean> {
  try {
    session = await ipc.updateSettings(settings);
    error = null;
    return true;
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
    return false;
  }
}

// ---------------------------------------------------------------------------
// Reads
// ---------------------------------------------------------------------------

export function getSession(): SessionState {
  return session;
}

export function getCurrentDriver() {
  return session.participants[session.current_index] ?? null;
}

export function getError(): string | null {
  return error;
}

export function isSessionComplete(): boolean {
  return sessionComplete;
}
