import { ABSENT_VALUE, formatNumber } from "@xrf/format";
import { Vector3d } from "@xrf/ipc/types/xrf-math";
import { Nullable } from "@xrf/types";

/**
 * Decimals of a displayed model coordinate. Coordinates are in metres, so this gives millimetres.
 */
const COORDINATE_DIGITS: number = 3;

/**
 * Formats a model coordinate.
 *
 * @param value - Coordinate in metres, or null.
 * @returns Coordinate to the millimetre, or a placeholder for null.
 */
export function formatCoordinate(value: Nullable<number>): string {
  return formatNumber(value, COORDINATE_DIGITS);
}

/**
 * Formats a coordinate triple.
 *
 * @param vector - Vector in metres, or null.
 * @returns Three coordinates, or a placeholder for null.
 */
export function formatVector(vector: Nullable<Vector3d>): string {
  return vector
    ? `${formatCoordinate(vector.x)}, ${formatCoordinate(vector.y)}, ${formatCoordinate(vector.z)}`
    : ABSENT_VALUE;
}
