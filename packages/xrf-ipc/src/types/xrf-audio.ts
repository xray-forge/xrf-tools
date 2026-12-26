// Auto-generated rust bindings. Do not edit it manually.

/** Output device of the system. */
export type AudioDeviceDescription = {
  /** Id of the device, stable across runs. */
  id: string;
  name: string;
  /** Whether this is the system's current default device. */
  isDefault: boolean;
};

/** Every `kind` the `AudioOutputChoice` union is told apart by, so a switch or a comparison names one. */
export enum EAudioOutputChoice {
  /** The system's default device, followed as the system changes it. */
  SYSTEM_DEFAULT = "systemDefault",
  /** One device by its id; the system default plays while it is missing. */
  DEVICE = "device",
}

/** Device the audio plays on. */
export type AudioOutputChoice =
  /** The system's default device, followed as the system changes it. */
  | { kind: "systemDefault" }
  /** One device by its id; the system default plays while it is missing. */
  | { kind: "device"; id: string };

/** Current state of the output. */
export type AudioOutputStatus = {
  /** Name of the playing device, or `None` while none could be opened. */
  deviceName: string | null;
  sampleRate: number;
  channels: number;
  /** Whether the system default plays because the chosen device is missing. */
  isFallback: boolean;
  /** Reason no device plays, or `None` while one does. */
  failure: string | null;
};

/**
 * Placement of spatial sounds at the ears: a head-related transfer function for headphones, or panning between two
 * speakers. Dry sound always pans.
 */
export enum EAudioSpatialization {
  HEADPHONES = "headphones",
  SPEAKERS = "speakers",
}

/** Every `EAudioSpatialization` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AudioSpatialization = `${EAudioSpatialization}`;

/** Id of a transport opened by an [`crate::AudioServer`]. */
export type AudioTransportId = number;

/** Playback state of a transport, as in a media element. */
export enum EAudioTransportPlayback {
  /** At the start, before playing or after a stop. */
  STOPPED = "stopped",
  PLAYING = "playing",
  /** Held at a paused or sought position. */
  PAUSED = "paused",
  /** Played to its end without looping; playing again starts over. */
  ENDED = "ended",
}

/** Every `EAudioTransportPlayback` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AudioTransportPlayback = `${EAudioTransportPlayback}`;

/** State of a transport for a player to show. */
export type AudioTransportState = {
  playback: AudioTransportPlayback;
  /** Current position in the sound. */
  position: number;
  duration: number;
  isLooped: boolean;
  /** Reason playing failed: the stream stopped decoding, or the audio thread refused the voice. */
  failure: string | null;
};

/** Waveform of a sound: the loudest sample over every channel in each equal stretch of its frames, with its duration. */
export type SoundPeaks = {
  /** Largest absolute sample of each stretch, from 0 to 1. */
  peaks: Array<number | null>;
  duration: number;
};
