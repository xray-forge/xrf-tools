import {
  LEVEL_OBJECT_KINDS,
  LEVEL_SOUND_EMITTERS_HELPER_KIND,
  LevelObject,
  LevelObjectKindEntry,
} from "@xrf/ipc/types/xrf-level-presentation";
import { RenderHelperOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { ILevelHelperOptions, isLevelHelperOn } from "@/core/level/lib/objects/level-helper-options";
import { getLevelSpawnIndex, toLevelObjectKey } from "@/core/level/lib/objects/level-object-kinds";
import { NO_NATIVE_HELPERS } from "@/core/render/lib/native/contract/native-view-options";

/**
 * Sorts numbers in place in ascending order, which the renderer and the world need to search the lists.
 */
function toAscending(values: Array<number>): Array<number> {
  return values.sort((first: number, second: number) => first - second);
}

/**
 * Returns the spawn indices of the spawned objects in ascending order, which are the ids of their models in the world.
 */
export function toLevelSpawnIndices(objects: ReadonlyArray<LevelObject>): Array<number> {
  return toAscending(
    objects
      .map((object: LevelObject) => getLevelSpawnIndex(object.id))
      .filter((index: Nullable<number>): index is number => index !== null)
  );
}

/**
 * Maps each object's key to its position in the listing, which is the backend's id of its helper.
 */
export function toLevelListingPlaceMap(listed: ReadonlyArray<LevelObject>): ReadonlyMap<string, number> {
  return new Map(listed.map((object: LevelObject, index: number) => [toLevelObjectKey(object.id), index]));
}

/**
 * Returns the helper ids of level objects in ascending order, without unlisted objects.
 *
 * @param objects - Level objects.
 * @param places - Listing position of each object by key, from `toLevelListingPlaceMap`.
 */
export function toLevelListingPlaces(
  objects: ReadonlyArray<LevelObject>,
  places: ReadonlyMap<string, number>
): Array<number> {
  return toAscending(
    objects
      .map((object: LevelObject) => places.get(toLevelObjectKey(object.id)))
      .filter((place: number | undefined): place is number => place !== undefined)
  );
}

/**
 * Level objects whose helpers a viewport draws differently.
 */
export interface ILevelHelperTargets {
  /** Selected objects, drawn highlighted and boxed, and never faded. */
  selected: ReadonlyArray<LevelObject>;
  /** Hidden objects, drawn without helpers. */
  hidden: ReadonlyArray<LevelObject>;
  /** Object under the pointer, highlighted half as strongly, boxed and never faded. */
  hovered: Nullable<LevelObject>;
}

/**
 * Converts helper options to the renderer's.
 *
 * @param helpers - Helper options of the view.
 * @param targets - Selected, hidden and hovered objects.
 * @param places - Listing position of each object by key.
 * @returns Renderer options, where bit `n` of `kinds` is row `n` of the kind table and the sound emitters use the bit
 *   after the last row.
 */
export function toLevelHelperRenderOptions(
  helpers: ILevelHelperOptions,
  targets: ILevelHelperTargets,
  places: ReadonlyMap<string, number>
): RenderHelperOptions {
  return {
    ...NO_NATIVE_HELPERS,
    distanceScale: helpers.distanceScale,
    hidden: toLevelListingPlaces(targets.hidden, places),
    hovered: targets.hovered ? (places.get(toLevelObjectKey(targets.hovered.id)) ?? null) : null,
    isRestFaded: helpers.isRestFaded,
    isShown: helpers.isShown,
    kinds: LEVEL_OBJECT_KINDS.reduce(
      (bits: number, entry: LevelObjectKindEntry, index: number) =>
        isLevelHelperOn(helpers, entry.kind) ? (bits | (1 << index)) >>> 0 : bits,
      helpers.isEmitterShown ? (1 << LEVEL_SOUND_EMITTERS_HELPER_KIND) >>> 0 : 0
    ),
    occludedStrength: helpers.occludedStrength,
    selected: toLevelListingPlaces(targets.selected, places),
  };
}
