export interface Avatar {
  id: string;
  label: string;
  render: string; // emoji now — swap to asset path or Svelte component in Phase 2
}

export const AVATARS: Avatar[] = [
  { id: "dino_brachio",  label: "Brachiosaurus", render: "🦕" },
  { id: "dino_trex",     label: "T-Rex",         render: "🦖" },
  { id: "dino_croc",     label: "Crocodile",     render: "🐊" },
  { id: "dino_turtle",   label: "Turtle",        render: "🐢" },
  { id: "dino_lizard",   label: "Lizard",        render: "🦎" },
  { id: "dino_dragon",   label: "Dragon",        render: "🐉" },
  { id: "dino_bone",     label: "Fossil",        render: "🦴" },
  { id: "dino_volcano",  label: "Volcano",       render: "🌋" },
  { id: "dino_rock",     label: "Boulder",       render: "🪨" },
  { id: "dino_plant",    label: "Fern",          render: "🌿" },
];

export const DEFAULT_AVATAR_ID = AVATARS[0].id;

export function renderAvatar(id: string): string {
  return AVATARS.find((a) => a.id === id)?.render ?? AVATARS[0].render;
}
