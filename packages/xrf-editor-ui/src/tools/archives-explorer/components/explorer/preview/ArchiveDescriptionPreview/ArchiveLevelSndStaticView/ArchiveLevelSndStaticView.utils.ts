import { formatNumber } from "@xrf/format";
import { ArchiveLevelSndStaticSound } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

/**
 * Describes the volume and pitch of a planted sound.
 *
 * @param sound - Sound to describe.
 * @returns Volume and frequency factors.
 */
export function describePlayback(sound: ArchiveLevelSndStaticSound): string {
  return `volume ${formatNumber(sound.volume, 2)} · frequency ${formatNumber(sound.frequency, 2)}`;
}

/**
 * Describes the time of day a planted sound plays in.
 *
 * @param sound - Sound to describe.
 * @returns First and last hour, or null for a sound that plays at any hour.
 */
export function describeSchedule(sound: ArchiveLevelSndStaticSound): Nullable<string> {
  return sound.isScheduled ? `Between ${formatHour(sound.activeFrom)} and ${formatHour(sound.activeTo)}` : null;
}

/**
 * Formats an hour of the day.
 *
 * @param hour - Whole hour, as the engine stores it.
 * @returns Hour as clock time, such as `07:00`.
 */
function formatHour(hour: number): string {
  return `${hour.toString().padStart(2, "0")}:00`;
}
