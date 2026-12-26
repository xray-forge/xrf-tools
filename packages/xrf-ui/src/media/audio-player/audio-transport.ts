import { Nullable } from "@xrf/types";

/**
 * Playback state of a transport, named as for a media element.
 */
export type TAudioPlayback = "stopped" | "playing" | "paused" | "ended";

/**
 * Playback state of a transport's sound.
 */
export interface IAudioTransportState {
  playback: TAudioPlayback;
  /** Current position in seconds. */
  position: number;
  /** Length of the sound in seconds. */
  duration: number;
  isLooped: boolean;
  /** Message of a playback failure, or null. */
  failure: Nullable<string>;
}

/**
 * Transport of one sound: its state, its peaks and the playback actions.
 *
 * The transport owns the playback state; the player keeps none.
 */
export interface IAudioTransport {
  state: IAudioTransportState;
  /** Loudest sample of each equal stretch of the sound, from 0 to 1, or null while unknown. */
  peaks: Nullable<Float32Array>;
  play(): void;
  pause(): void;
  /**
   * Moves the playback position.
   *
   * @param position - Position in seconds.
   */
  seek(position: number): void;
  setLooped(isLooped: boolean): void;
}
