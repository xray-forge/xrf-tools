import { LevelObject, LevelObjectsDescription } from "@xrf/ipc/types/xrf-level-presentation";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { ERenderLevelHit, RenderLevelHit } from "@xrf/ipc/types/xrf-renderer-contract";
import { IPoint3, toXraySpace } from "@xrf/math";
import { Maybe, Nullable } from "@xrf/types";

import { getLevelSpawnIndex, toLevelObjectKey } from "@/core/level/lib/objects/level-object-kinds";
import { toLevelObjectPosition } from "@/core/level/lib/objects/level-object-sphere";
import { findLevelSurface } from "@/core/level/lib/surface/level-surface-summary";

/**
 * Kind of a level pick.
 */
export enum ELevelPick {
  /** Surface of a sector, drawn by a shader table entry. */
  SURFACE = "surface",
  /** Object placed in the level. */
  OBJECT = "object",
}

/**
 * Picked part of the open level, with the picked point in the level's own coordinates.
 */
export type TLevelPick =
  | {
      kind: ELevelPick.SURFACE;
      sector: number;
      /** Shader table entry that draws the surface. */
      shaderId: number;
      /** Instanced mesh of the sector, or null for baked geometry and impostors. */
      mesh: Nullable<number>;
      /** Instance of the mesh or impostor run, or null for baked geometry. */
      place: Nullable<number>;
      /** Whether the surface is a clump of trees drawn as an impostor. */
      isImpostor: boolean;
      point: IPoint3;
    }
  | {
      kind: ELevelPick.OBJECT;
      object: LevelObject;
      /** Visual named by the object's spawn, or an empty string for none. */
      visual: string;
      point: IPoint3;
    };

/**
 * Pick of a level object.
 */
export type TLevelObjectPick = Extract<TLevelPick, { kind: ELevelPick.OBJECT }>;

/**
 * Creates a pick of a level object.
 *
 * @param object - Level object.
 * @param objects - Listing that contains it and names its visual.
 * @param point - Picked point in the level's own coordinates, by default the object's position.
 * @returns The pick.
 */
export function toLevelObjectPick(
  object: LevelObject,
  objects: Nullable<LevelObjectsDescription>,
  point: IPoint3 = toLevelObjectPosition(object.transform)
): TLevelObjectPick {
  const visual: Nullable<number> = object.spawn?.visual ?? null;

  return {
    kind: ELevelPick.OBJECT,
    object,
    point,
    visual: visual === null ? "" : (objects?.visuals[visual] ?? ""),
  };
}

/**
 * Finds the object with a given spawn index, or null when none is listed.
 */
export function findLevelSpawnObject(objects: Nullable<LevelObjectsDescription>, index: number): Nullable<LevelObject> {
  return objects?.objects.find((it: LevelObject) => getLevelSpawnIndex(it.id) === index) ?? null;
}

/**
 * Converts a renderer hit to a level pick.
 *
 * @param hit - Hit of the native viewport.
 * @param objects - Current listing of the level's objects.
 * @returns The pick, or null for an object missing from the listing.
 */
export function toLevelPick(hit: RenderLevelHit, objects: Nullable<LevelObjectsDescription>): Nullable<TLevelPick> {
  const [x, y, z] = hit.point;
  const point: IPoint3 = toXraySpace({ x: x ?? 0, y: y ?? 0, z: z ?? 0 });

  if (hit.kind === ERenderLevelHit.SPAWN || hit.kind === ERenderLevelHit.HELPER) {
    // A drawn model carries its spawn index, and a helper its object's position in the listing.
    const object: Nullable<LevelObject> =
      hit.kind === ERenderLevelHit.SPAWN
        ? findLevelSpawnObject(objects, hit.object)
        : (objects?.objects[hit.object] ?? null);

    return object ? toLevelObjectPick(object, objects, point) : null;
  }

  return {
    isImpostor: hit.isImpostor,
    kind: ELevelPick.SURFACE,
    mesh: hit.mesh,
    place: hit.place,
    point,
    sector: hit.sector,
    shaderId: hit.shaderId,
  };
}

/**
 * Parts of an open level that picks refer to.
 */
export interface ILevelPickParts {
  objects: Nullable<LevelObjectsDescription>;
  /** Shader table, indexed by shader id. */
  surfaces: Nullable<ReadonlyArray<XraySurfaceDescriptor>>;
}

/**
 * Finds a level object again in a new listing, by its kind and name.
 *
 * The first match is used. A child is searched under its relocated parent, since names such as `wp00` repeat across
 * parents.
 *
 * @param object - Object of the old listing.
 * @param before - Old listing, which contains its parent.
 * @param after - New listing.
 * @returns The object in the new listing, or null when it is gone.
 */
export function relocateLevelObject(
  object: LevelObject,
  before: Nullable<LevelObjectsDescription>,
  after: Nullable<LevelObjectsDescription>
): Nullable<LevelObject> {
  function isNamed(it: LevelObject): boolean {
    return it.kind === object.kind && it.name === object.name;
  }

  if (!object.parent) {
    return after?.objects.find((it: LevelObject) => !it.parent && isNamed(it)) ?? null;
  }

  const parentKey: string = toLevelObjectKey(object.parent);
  const parent: Maybe<LevelObject> = before?.objects.find((it: LevelObject) => toLevelObjectKey(it.id) === parentKey);
  const moved: Nullable<LevelObject> = parent ? relocateLevelObject(parent, before, after) : null;

  if (!moved) {
    return null;
  }

  const movedKey: string = toLevelObjectKey(moved.id);

  return (
    after?.objects.find((it: LevelObject) => it.parent && toLevelObjectKey(it.parent) === movedKey && isNamed(it)) ??
    null
  );
}

/**
 * Finds level objects again in a new listing, keeping their order and dropping missing ones.
 *
 * @param objects - Objects of the old listing.
 * @param before - Old listing.
 * @param after - New listing.
 * @returns The objects in the new listing.
 */
export function relocateLevelObjects(
  objects: ReadonlyArray<LevelObject>,
  before: Nullable<LevelObjectsDescription>,
  after: Nullable<LevelObjectsDescription>
): Array<LevelObject> {
  return objects
    .map((object: LevelObject) => relocateLevelObject(object, before, after))
    .filter((object: Nullable<LevelObject>): object is LevelObject => object !== null);
}

/**
 * Finds a pick again after the level's parts were read anew, which may renumber them.
 *
 * An object is matched by its kind and name, a surface by the shader and textures of its entry; the first match is
 * used. A surface keeps its picked point.
 *
 * @param pick - Current pick.
 * @param before - Parts the pick refers to.
 * @param after - New parts.
 * @returns The updated pick, the same instance when nothing changed, or null when it is gone.
 */
export function relocateLevelPick(
  pick: TLevelPick,
  before: ILevelPickParts,
  after: ILevelPickParts
): Nullable<TLevelPick> {
  if (pick.kind === ELevelPick.OBJECT) {
    if (after.objects === before.objects) {
      return pick;
    }

    const object: Nullable<LevelObject> = relocateLevelObject(pick.object, before.objects, after.objects);

    return object ? toLevelObjectPick(object, after.objects) : null;
  }

  // A table read for the first time is the one the surface was picked from.
  if (after.surfaces === before.surfaces || !before.surfaces) {
    return pick;
  }

  const entry: Maybe<XraySurfaceDescriptor> = before.surfaces[pick.shaderId];
  const shaderId: Nullable<number> = entry && after.surfaces ? findLevelSurface(entry, after.surfaces) : null;

  if (shaderId === null) {
    return null;
  }

  return shaderId === pick.shaderId ? pick : { ...pick, shaderId };
}
