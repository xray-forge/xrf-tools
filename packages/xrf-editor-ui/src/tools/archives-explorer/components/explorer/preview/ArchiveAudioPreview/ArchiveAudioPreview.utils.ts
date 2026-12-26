import { Nullable } from "@xrf/types";

/**
 * Formats a channel count, naming mono and stereo.
 *
 * @param channels - Channels the stream header declares, or null when the header is unreadable.
 * @returns Channel description, or a dash for null.
 */
export function formatAudioChannels(channels: Nullable<number>): string {
  switch (channels) {
    case null:
      return "-";

    case 1:
      return "1 (mono)";

    case 2:
      return "2 (stereo)";

    default:
      return String(channels);
  }
}
