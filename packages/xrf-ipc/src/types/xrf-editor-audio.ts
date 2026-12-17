// Auto-generated rust bindings. Do not edit it manually.

import { AudioOutputChoice, AudioSpatialization } from "#/types/xrf-audio";
import { AudioVolumes } from "#/types/xrf-audio-scene";

/**
 * How the application plays sound, kept by the backend between runs so it holds before any page loads; stored
 * settings that no longer read fall back to the defaults.
 */
export type AudioSettings = {
  /** The device sound plays on. */
  output: AudioOutputChoice;
  volumes: AudioVolumes;
  /**
   * Share of the master volume heard while no window of the application has the focus, from 0 (silent, the default) to
   * 1 (as in the foreground).
   */
  background?: number | null;
  /**
   * Whether spatial sounds go through the HRTF for headphones or are panned for speakers; older settings without it
   * take headphones.
   */
  spatialization?: AudioSpatialization;
};
