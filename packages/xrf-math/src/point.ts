import { Maybe, Nullable } from "@xrf/types";

/**
 * Point or direction with named axes, in the space its holder states.
 */
export interface IPoint3 {
  x: number;
  y: number;
  z: number;
}

/**
 * Converts a point received over IPC, whose axis is null when the Rust float was not finite.
 *
 * @param vector - Point as received, possibly absent.
 * @returns The point, with zero for an absent axis or point.
 */
export function toPoint3(vector: Maybe<{ x: Nullable<number>; y: Nullable<number>; z: Nullable<number> }>): IPoint3 {
  return { x: vector?.x ?? 0, y: vector?.y ?? 0, z: vector?.z ?? 0 };
}
