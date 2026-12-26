import { formatNumber, formatSeconds } from "@xrf/format";
import { ArchiveAnimationChannel, ArchivePpeColor, ArchivePpeDescription } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the number of parameters that have keys.
 *
 * @param description - Effect to describe.
 * @returns Phrase for the caption of the key count.
 */
export function describeKeyedParameters(description: ArchivePpeDescription): string {
  const values: number = description.values.filter((channel: ArchiveAnimationChannel) => channel.keys).length;
  const colors: number = description.colors.filter((color: ArchivePpeColor) => color.keys).length;
  const graded: number = description.colorMap?.influence.keys ? 1 : 0;
  const keyed: number = values + colors + graded;
  const total: number = description.values.length + description.colors.length + (description.colorMap ? 1 : 0);

  return keyed
    ? `Across ${keyed} of the ${total} parameters; the rest are stored empty`
    : `Across none of the ${total} parameters, so the effect changes nothing`;
}

/**
 * Describes the keys of a colour parameter over its three channels, and its base value.
 *
 * @param color - Colour to describe.
 * @returns Phrase for the caption of the colour section.
 */
export function describeColor(color: ArchivePpeColor): string {
  const keys: string = color.keys
    ? `${color.keys} ${color.keys === 1 ? "key" : "keys"} over ${formatSeconds(color.lengthSeconds)}`
    : "No keys on any channel";

  return `${keys} · base ${formatNumber(color.base, 3)}, which the engine stores and never reads`;
}
