/**
 * Typed functions for the commands of the Rust side.
 *
 * Components call these instead of `invoke`, so TypeScript knows the arguments
 * and the result. Each one matches a command in `src-tauri/src/commands.rs`.
 */

import { invoke } from '@tauri-apps/api/core';

/** Returns the names of the rule presets shipped with the app. */
export function presetNames(): Promise<string[]> {
  return invoke('preset_names');
}
