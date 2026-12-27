// Auto-generated rust bindings. Do not edit it manually.

/**
 * Linear volume per category under the master, from 0 (silent) to 1 (as recorded). The schema clamps to that range and
 * reads NaN as silence. Hosts persist it and turn it into mixer gains.
 */
export type AudioVolumes = {
  /** Overall volume, which scales every other one. */
  master: number | null;
  /** A level's music tracks. */
  music: number | null;
  /** Static sounds, weather ambience, rain, thunder and ambient effects. */
  ambience: number | null;
  /** Sounds of world objects, such as anomalies and campfires. */
  world: number | null;
  /** Tool previews, such as an archived sound. */
  previews: number | null;
};
