import { AudioVolumes } from "@xrf/ipc/types/xrf-audio-scene";
import { saturate } from "@xrf/math";
import { Nullable } from "@xrf/types";

/**
 * Category with its own volume setting, including the master.
 */
export type TAudioVolume = keyof AudioVolumes;

/**
 * Volume categories in the order the settings list them.
 */
export const AUDIO_VOLUMES: ReadonlyArray<TAudioVolume> = ["master", "music", "ambience", "world", "previews"];

export const AUDIO_VOLUME_LABELS: Readonly<Record<TAudioVolume, string>> = {
  master: "Master",
  music: "Music",
  ambience: "Ambience",
  world: "World",
  previews: "Previews",
};

export const AUDIO_VOLUME_DESCRIPTIONS: Readonly<Record<TAudioVolume, string>> = {
  master: "Everything the application plays.",
  music: "A level's music tracks.",
  ambience: "Static sounds, the weather's ambient channels, rain, thunder and ambient effects.",
  world: "Sounds at the world's objects: anomalies and campfires.",
  previews: "Sounds a tool previews, such as an archived sound.",
};

/**
 * Reads a volume from the backend in `[0, 1]`, or 1 when it sent no finite number.
 */
export function readAudioVolume(volume: Nullable<number> | undefined): number {
  return typeof volume === "number" && Number.isFinite(volume) ? saturate(volume) : 1;
}
