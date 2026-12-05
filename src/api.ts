// The only place the UI talks to the Rust backend. Command names and payload
// shapes must match `src-tauri/src/lib.rs` and `src-tauri/src/clip.rs`.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Clip = {
  id: number;
  text: string;
  sourceApp: string | null;
  /** Unix time in milliseconds. */
  createdAt: number;
};

export const recentClips = (limit?: number) => invoke<Clip[]>("recent_clips", { limit });

export const copyClip = (id: number) => invoke<void>("copy_clip", { id });

export const onClipCaptured = (handler: (clip: Clip) => void): Promise<UnlistenFn> =>
  listen<Clip>("clip-captured", (event) => handler(event.payload));
