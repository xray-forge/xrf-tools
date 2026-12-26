// Auto-generated rust bindings. Do not edit it manually.

import { AudioOutputChoice, AudioSpatialization } from "#/types/xrf-audio";
import { AudioVolumes } from "#/types/xrf-audio-scene";

/**
 * Audio settings of the application, stored by the backend so they apply before any page loads.
 *
 * Stored settings that can no longer be read fall back to the defaults.
 */
export type AudioSettings = {
  /** Device sound plays on. */
  output: AudioOutputChoice;
  volumes: AudioVolumes;
  /**
   * Share of the master volume heard while no window has the focus, from 0 (silent, the default) to 1 (as in the
   * foreground).
   */
  background?: number | null;
  /** Whether spatial sounds use the HRTF for headphones, the default, or are panned for speakers. */
  spatialization?: AudioSpatialization;
};
