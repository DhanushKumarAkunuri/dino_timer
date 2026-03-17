import { invoke } from "@tauri-apps/api/core";
import type { Participant, SessionState, Settings } from "./types";

export async function getSessionState(): Promise<SessionState> {
  return invoke<SessionState>("get_session_state");
}

export async function startSession(): Promise<void> {
  return invoke<void>("start_session");
}

export async function pauseSession(): Promise<void> {
  return invoke<void>("pause_session");
}

export async function stopSession(): Promise<void> {
  return invoke<void>("stop_session");
}

export async function nextTurn(): Promise<SessionState> {
  return invoke<SessionState>("next_turn");
}

export async function addParticipant(
  name: string,
  emoji: string
): Promise<SessionState> {
  return invoke<SessionState>("add_participant", { name, emoji });
}

export async function removeParticipant(id: string): Promise<SessionState> {
  return invoke<SessionState>("remove_participant", { id });
}

export async function reorderParticipants(
  ids: string[]
): Promise<SessionState> {
  return invoke<SessionState>("reorder_participants", { ids });
}

export async function updateSettings(
  settings: Settings
): Promise<SessionState> {
  return invoke<SessionState>("update_settings", { settings });
}
