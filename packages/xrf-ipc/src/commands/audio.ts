// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import {
  AudioDeviceDescription,
  AudioOutputStatus,
  AudioTransportId,
  AudioTransportState,
  SoundPeaks,
} from "#/types/xrf-audio";
import { AudioSettings } from "#/types/xrf-editor-audio";

/** The wire name of every command of the `audio` plugin. */
export enum EAudioCommand {
  CLOSE_PREVIEW = "plugin:audio|close_preview",
  DESCRIBE_OUTPUT = "plugin:audio|describe_output",
  DESCRIBE_SETTINGS = "plugin:audio|describe_settings",
  LIST_DEVICES = "plugin:audio|list_devices",
  PAUSE_PREVIEW = "plugin:audio|pause_preview",
  PLAY_PREVIEW = "plugin:audio|play_preview",
  READ_PREVIEW_PEAKS = "plugin:audio|read_preview_peaks",
  SEEK_PREVIEW = "plugin:audio|seek_preview",
  SET_PREVIEW_LOOPED = "plugin:audio|set_preview_looped",
  SET_SETTINGS = "plugin:audio|set_settings",
  STOP_PREVIEW = "plugin:audio|stop_preview",
  WATCH_PREVIEW = "plugin:audio|watch_preview",
}

/** Commands */
export const audioCommands = {
  /** Stops and closes the preview; one already closed is ignored. */
  closePreview: (transport: AudioTransportId) => __TAURI_INVOKE<void>(EAudioCommand.CLOSE_PREVIEW, { transport }),
  /** Returns the device sound plays on now, or the reason none does. */
  describeOutput: () => __TAURI_INVOKE<AudioOutputStatus>(EAudioCommand.DESCRIBE_OUTPUT),
  /** Returns the application's audio settings: device, volumes, background share and spatialization. */
  describeSettings: () => __TAURI_INVOKE<AudioSettings>(EAudioCommand.DESCRIBE_SETTINGS),
  /** Lists the system's current output devices, with the default one marked. */
  listDevices: () => __TAURI_INVOKE<Array<AudioDeviceDescription>>(EAudioCommand.LIST_DEVICES),
  /** Pauses the preview at its current position. */
  pausePreview: (transport: AudioTransportId) => __TAURI_INVOKE<null>(EAudioCommand.PAUSE_PREVIEW, { transport }),
  /** Plays the preview from its current position, or from the start once it has ended. */
  playPreview: (transport: AudioTransportId) => __TAURI_INVOKE<null>(EAudioCommand.PLAY_PREVIEW, { transport }),
  /**
   * Reads the preview's waveform: the loudest sample of each of `count` equal stretches of the sound, decoded on the
   * pool.
   */
  readPreviewPeaks: (transport: AudioTransportId, count: number) =>
    __TAURI_INVOKE<SoundPeaks>(EAudioCommand.READ_PREVIEW_PEAKS, { transport, count }),
  /**
   * Moves the preview to `position` in milliseconds, clamped to the sound.
   *
   * A playing preview continues from there, and any other is paused there.
   */
  seekPreview: (transport: AudioTransportId, position: number) =>
    __TAURI_INVOKE<null>(EAudioCommand.SEEK_PREVIEW, { transport, position }),
  /** Sets whether the preview starts over at its end. */
  setPreviewLooped: (transport: AudioTransportId, isLooped: boolean) =>
    __TAURI_INVOKE<null>(EAudioCommand.SET_PREVIEW_LOOPED, { transport, isLooped }),
  /** Applies `settings`, stores them for the next run and returns them as stored, with every volume clamped to its range. */
  setSettings: (settings: AudioSettings) => __TAURI_INVOKE<AudioSettings>(EAudioCommand.SET_SETTINGS, { settings }),
  /** Stops the preview and returns it to its start. */
  stopPreview: (transport: AudioTransportId) => __TAURI_INVOKE<null>(EAudioCommand.STOP_PREVIEW, { transport }),
  /** Sends the preview's state, position included, to `states` now and on every change, until the preview closes. */
  watchPreview: (transport: AudioTransportId, states: Channel<AudioTransportState>) =>
    __TAURI_INVOKE<null>(EAudioCommand.WATCH_PREVIEW, { transport, states }),
};

/** What each command of the `audio` plugin takes and resolves to, keyed by its wire name. */
export interface IAudioCommandSignatures {
  [EAudioCommand.CLOSE_PREVIEW]: IIpcCommandSignature<typeof audioCommands.closePreview, ["transport"]>;
  [EAudioCommand.DESCRIBE_OUTPUT]: IIpcCommandSignature<typeof audioCommands.describeOutput, []>;
  [EAudioCommand.DESCRIBE_SETTINGS]: IIpcCommandSignature<typeof audioCommands.describeSettings, []>;
  [EAudioCommand.LIST_DEVICES]: IIpcCommandSignature<typeof audioCommands.listDevices, []>;
  [EAudioCommand.PAUSE_PREVIEW]: IIpcCommandSignature<typeof audioCommands.pausePreview, ["transport"]>;
  [EAudioCommand.PLAY_PREVIEW]: IIpcCommandSignature<typeof audioCommands.playPreview, ["transport"]>;
  [EAudioCommand.READ_PREVIEW_PEAKS]: IIpcCommandSignature<
    typeof audioCommands.readPreviewPeaks,
    ["transport", "count"]
  >;
  [EAudioCommand.SEEK_PREVIEW]: IIpcCommandSignature<typeof audioCommands.seekPreview, ["transport", "position"]>;
  [EAudioCommand.SET_PREVIEW_LOOPED]: IIpcCommandSignature<
    typeof audioCommands.setPreviewLooped,
    ["transport", "isLooped"]
  >;
  [EAudioCommand.SET_SETTINGS]: IIpcCommandSignature<typeof audioCommands.setSettings, ["settings"]>;
  [EAudioCommand.STOP_PREVIEW]: IIpcCommandSignature<typeof audioCommands.stopPreview, ["transport"]>;
  [EAudioCommand.WATCH_PREVIEW]: IIpcCommandSignature<typeof audioCommands.watchPreview, ["transport", "states"]>;
}
