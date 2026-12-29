import { invoke } from '@tauri-apps/api/core';

/** Returns the names of the rule presets shipped with the app. */
export function presetNames(): Promise<string[]> {
  return invoke('preset_names');
}
