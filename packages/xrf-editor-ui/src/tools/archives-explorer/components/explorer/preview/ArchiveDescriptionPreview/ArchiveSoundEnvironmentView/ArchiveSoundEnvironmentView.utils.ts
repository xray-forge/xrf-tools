import { formatNumber, formatSeconds } from "@xrf/format";
import { ArchiveSoundEnvironment } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the reverb of a preset.
 *
 * @param environment - Preset to describe.
 * @returns Decay time in seconds and environment size in metres.
 */
export function describeSpace(environment: ArchiveSoundEnvironment): string {
  return `${formatSeconds(environment.decayTime)} decay · ${formatNumber(environment.environmentSize, 1)} m`;
}

/**
 * Describes the room levels of a preset.
 *
 * @param environment - Preset to describe.
 * @returns Room level and its high-frequency level, with the EAX preset when the file names one.
 */
export function describeLevels(environment: ArchiveSoundEnvironment): string {
  const room: string = formatNumber(environment.room, 0);
  const roomHf: string = formatNumber(environment.roomHf, 0);
  const levels: string = `room ${room} · high ${roomHf}`;

  return environment.environment === null ? levels : `${levels} · EAX preset ${environment.environment}`;
}
