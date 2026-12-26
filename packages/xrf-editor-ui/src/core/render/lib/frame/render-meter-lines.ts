import { ABSENT_VALUE, formatNumber } from "@xrf/format";
import { RenderMeterReading } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

/**
 * Formats a luminance to three figures, or as a whole number from 1000.
 *
 * @param value - Luminance, or null when none was read.
 */
export function formatRenderLuminance(value: Nullable<number>): string {
  if (value === null || !Number.isFinite(value)) {
    return ABSENT_VALUE;
  }

  return value >= 1000 ? Math.round(value).toString() : value.toPrecision(3);
}

/**
 * Formats stops about middle grey, signed, to two decimals.
 *
 * @param stops - Stops, or null when none were read.
 */
function formatStops(stops: Nullable<number>): string {
  return stops !== null && Number.isFinite(stops) && stops >= 0 ? `+${stops.toFixed(2)}` : formatNumber(stops, 2);
}

/**
 * Formats the reading of the spot meter as lines.
 *
 * The first line has the exposed light in stops about middle grey, then the light before the exposure: cd/m² with EV100
 * in linear lighting, or engine units with the exposure's scale.
 *
 * When a surface lies under the spot, further lines have its albedo, gloss and distance, and the light it receives. A
 * missing value shows as absent.
 */
export function toRenderMeterLines(meter: RenderMeterReading): Array<string> {
  const luminance: string = formatRenderLuminance(meter.luminance);
  const light: string =
    meter.ev100 === null
      ? `L ${luminance} · ×${formatNumber(meter.exposure, 2)}`
      : `L ${luminance} cd/m² · EV100 ${formatNumber(meter.ev100, 1)}`;
  const lines: Array<string> = [`Meter ${formatStops(meter.stops)} EV · ${light}`];

  if (meter.albedo !== null && meter.gloss !== null && meter.distance !== null) {
    lines.push(
      `albedo ${formatNumber(meter.albedo, 3)} · gloss ${formatNumber(meter.gloss, 2)} · ${formatNumber(meter.distance, 1)} m`
    );
  }

  if (meter.diffuse !== null && meter.specular !== null) {
    lines.push(`light ${meter.diffuse.toPrecision(3)} · specular ${meter.specular.toPrecision(3)}`);
  }

  return lines;
}
