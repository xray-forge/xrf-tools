import {
  ELevelObjectId,
  ELevelObjectShape,
  ELevelRestriction,
  LevelObject,
  LevelObjectPatrol,
  LevelObjectShape,
  LevelPatrolLink,
  LevelRestriction,
  LevelSoundWindow,
} from "@xrf/ipc/types/xrf-level-presentation";
import { Vector3d } from "@xrf/ipc/types/xrf-math";
import { toPoint3 } from "@xrf/math";
import { assertExhaustive, Maybe, Nullable } from "@xrf/types";

import { toLevelObjectKey } from "@/core/level/lib/objects/level-object-kinds";

/**
 * Formats metres with up to two decimals.
 */
function formatMetres(value: number): string {
  return `${Number(value.toFixed(2))} m`;
}

/**
 * Describes a restrictor's effect for the Inspector.
 */
export function describeLevelRestriction(restriction: LevelRestriction): string {
  switch (restriction) {
    case ELevelRestriction.NONE:
      return "No one by itself";
    case ELevelRestriction.OUT:
      return "Keeps out";
    case ELevelRestriction.IN:
      return "Keeps in";
    default:
      return assertExhaustive(restriction);
  }
}

/**
 * Lists the points that a patrol point leads to, by name and with the probability of each way.
 *
 * @param point - Patrol point.
 * @param objects - Objects of the level, including the path and its points.
 * @returns The descriptions, empty for an object that is not a patrol point.
 */
export function listLevelPatrolLeads(point: LevelObject, objects: ReadonlyArray<LevelObject>): Array<string> {
  if (point.id.source !== ELevelObjectId.PATROL_POINT || !point.parent) {
    return [];
  }

  const { path, point: from } = point.id;
  const parentKey: string = toLevelObjectKey(point.parent);
  const patrol: Maybe<LevelObjectPatrol> = objects.find(
    (it: LevelObject) => toLevelObjectKey(it.id) === parentKey
  )?.patrol;
  const names: ReadonlyMap<number, string> = new Map(
    objects.flatMap((it: LevelObject): Array<[number, string]> =>
      it.id.source === ELevelObjectId.PATROL_POINT && it.id.path === path ? [[it.id.point, it.name]] : []
    )
  );

  return (patrol?.links ?? [])
    .filter((link: LevelPatrolLink) => link.from === from)
    .map(
      (link: LevelPatrolLink) =>
        `${names.get(link.to) ?? `point ${link.to}`} (${Number((link.weight ?? 0).toFixed(2))})`
    );
}

/**
 * Formats milliseconds as seconds with up to one decimal.
 */
function formatSeconds(milliseconds: number): string {
  return `${Number((milliseconds / 1000).toFixed(1))} s`;
}

/**
 * Formats a time of the game day from its milliseconds since midnight.
 */
function formatDayTime(milliseconds: number): string {
  const minutes: number = Math.floor(milliseconds / 60_000) % (24 * 60);

  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

/**
 * Describes a time window of a static sound for the Inspector.
 *
 * `SStaticSound` reads a window of two zeros as the sound's default.
 *
 * @param window - Start and end in milliseconds.
 * @param kind - Meaning of the window: hours of the game day when the sound plays, length of a play, or pause between
 *   plays.
 */
export function describeLevelSoundWindow(window: LevelSoundWindow, kind: "active" | "play" | "pause"): string {
  const { from, to } = window;

  if (from === 0 && to === 0) {
    return { active: "All day", pause: "Looped without a pause", play: "The whole sound" }[kind];
  }

  return kind === "active"
    ? `${formatDayTime(from)} to ${formatDayTime(to)}`
    : `${formatSeconds(from)} to ${formatSeconds(to)}`;
}

/**
 * Formats the channels of an authored colour with two decimals each.
 *
 * @param color - Linear channels, from 0 to 1.
 */
export function describeLevelColor(color: ReadonlyArray<Nullable<number>>): string {
  return color.map((channel: Nullable<number>) => (channel ?? 0).toFixed(2)).join(" ");
}

/**
 * Describes the kind and size of a volume's shape: a sphere's radius or a box's three sides.
 */
export function describeLevelShape(shape: LevelObjectShape): string {
  if (shape.kind === ELevelObjectShape.SPHERE) {
    return `Sphere, ${formatMetres(shape.radius ?? 0)} radius`;
  }

  const sides: Array<string> = shape.axes.map((axis: Vector3d) => {
    const { x, y, z } = toPoint3(axis);

    return formatMetres(Math.hypot(x, y, z));
  });

  return `Box, ${sides.join(" × ")}`;
}
