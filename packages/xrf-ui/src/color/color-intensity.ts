/**
 * Red, green and blue channels of an engine colour, unbounded above.
 */
export type TColorChannels = readonly [number, number, number];

/**
 * Colour as a picker holds it, with channels from 0 to 255.
 */
export interface IPickedColor {
  r: number;
  g: number;
  b: number;
}

/**
 * Returns the intensity of an engine colour: its brightest channel, but at least one.
 */
export function toColorIntensity(channels: TColorChannels): number {
  return Math.max(1, ...channels);
}

/**
 * Converts an engine colour to the picker's range.
 *
 * @param channels - Engine colour; negative channels become zero.
 * @param intensity - Intensity to divide by, from `toColorIntensity`.
 * @returns Colour with channels rounded to 0 to 255.
 */
export function toPickedColor(channels: TColorChannels, intensity: number): IPickedColor {
  const [r, g, b] = channels.map((channel: number) => Math.round((Math.max(0, channel) / intensity) * 255));

  return { b, g, r };
}

/**
 * Converts a picked colour back to an engine colour.
 *
 * @param picked - Colour chosen in the picker.
 * @param intensity - Intensity to multiply by.
 * @returns Engine colour at that intensity.
 */
export function fromPickedColor(picked: IPickedColor, intensity: number): TColorChannels {
  return [(picked.r / 255) * intensity, (picked.g / 255) * intensity, (picked.b / 255) * intensity];
}

/**
 * Rescales an engine colour to another intensity.
 *
 * @param channels - Engine colour.
 * @param intensity - Its current intensity; zero gives black.
 * @param next - Intensity to reach.
 * @returns The same colour at the new intensity.
 */
export function rescaleColor(channels: TColorChannels, intensity: number, next: number): TColorChannels {
  const scale: number = intensity > 0 ? next / intensity : 0;

  return [channels[0] * scale, channels[1] * scale, channels[2] * scale];
}
