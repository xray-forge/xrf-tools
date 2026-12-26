import { formatDegrees } from "@xrf/format";
import { clamp, IPoint3, toDegrees, toRadians, toRendererFacing, toRendererSpace } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { formatLevelPoint, ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { ILevelViewpoint } from "@/core/level/lib/camera/level-viewpoint";

/**
 * Camera place in the readout's units: metres and degrees.
 */
export interface ILevelGoTo {
  x: number;
  y: number;
  z: number;
  heading: number;
  pitch: number;
}

/**
 * Values in the readout's order, which bare numbers follow.
 */
const LEVEL_GO_TO_KEYS: ReadonlyArray<keyof ILevelGoTo> = ["x", "y", "z", "heading", "pitch"];

/**
 * Named values of the readout, such as `x -394.9 y 4.6 z 167.7 h 102.2° p -21.7°`.
 */
const STATED: RegExp = /\b([xyzhp])\s*[:=]?\s*(-?\d+(?:\.\d+)?)/gi;

/**
 * Bare number, as in a config position: `-394.9, 4.6, 167.7`.
 */
const NUMBER: RegExp = /-?\d+(?:\.\d+)?/g;

/**
 * Value each readout name stands for.
 */
const STATED_KEYS: Readonly<Record<string, keyof ILevelGoTo>> = { h: "heading", p: "pitch", x: "x", y: "y", z: "z" };

/**
 * Steepest pitch in degrees; straight up or down would lose the heading.
 */
const MAX_PITCH: number = 89.9;

/**
 * Converts a camera reading to the readout's units.
 */
export function toLevelGoTo(camera: ILevelCamera): ILevelGoTo {
  return {
    heading: toDegrees(camera.heading),
    pitch: toDegrees(camera.pitch),
    x: camera.position.x,
    y: camera.position.y,
    z: camera.position.z,
  };
}

/**
 * Formats a place as the camera readout does, in the form `parseLevelGoTo` reads.
 */
export function formatLevelGoTo(goTo: ILevelGoTo): string {
  return `${formatLevelPoint(goTo)} h ${formatDegrees(goTo.heading, 1)} p ${formatDegrees(goTo.pitch, 1)}`;
}

/**
 * Returns whether every value of a place is a finite number.
 */
export function isLevelGoTo(value: Partial<Record<keyof ILevelGoTo, unknown>>): value is ILevelGoTo {
  return LEVEL_GO_TO_KEYS.every(
    (key: keyof ILevelGoTo) => typeof value[key] === "number" && Number.isFinite(value[key])
  );
}

/**
 * Rounds each value of a place to a number of decimals.
 */
export function toRoundedLevelGoTo(goTo: ILevelGoTo, decimals: number): ILevelGoTo {
  const scale: number = 10 ** decimals;

  return {
    heading: Math.round(goTo.heading * scale) / scale,
    pitch: Math.round(goTo.pitch * scale) / scale,
    x: Math.round(goTo.x * scale) / scale,
    y: Math.round(goTo.y * scale) / scale,
    z: Math.round(goTo.z * scale) / scale,
  };
}

/**
 * Parses a place from the readout's text or from bare numbers in its order.
 *
 * @param text - Whole or partial readout text, or bare numbers as a config writes a position.
 * @param current - Place that fills in the values missing from the text.
 * @returns The place, or null when the text has no value.
 */
export function parseLevelGoTo(text: string, current: ILevelGoTo): Nullable<ILevelGoTo> {
  const stated: Partial<ILevelGoTo> = {};

  for (const [, name, value] of text.matchAll(STATED)) {
    stated[STATED_KEYS[name.toLowerCase()]] = Number(value);
  }

  // Text without named values is read as bare numbers.
  if (!Object.keys(stated).length) {
    (text.match(NUMBER) ?? []).slice(0, LEVEL_GO_TO_KEYS.length).forEach((value: string, index: number) => {
      stated[LEVEL_GO_TO_KEYS[index]] = Number(value);
    });
  }

  return Object.keys(stated).length ? { ...current, ...stated } : null;
}

/**
 * Converts a place to a viewpoint in renderer space, with the target a metre ahead.
 */
export function toLevelGoToViewpoint(goTo: ILevelGoTo): ILevelViewpoint {
  const position: IPoint3 = toRendererSpace({ x: goTo.x, y: goTo.y, z: goTo.z });
  const pitch: number = clamp(goTo.pitch, -MAX_PITCH, MAX_PITCH);
  const facing: IPoint3 = toRendererFacing({ heading: toRadians(goTo.heading), pitch: toRadians(pitch) });

  return {
    position,
    target: { x: position.x + facing.x, y: position.y + facing.y, z: position.z + facing.z },
  };
}
