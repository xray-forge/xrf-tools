import { MapAnnotationsWriteRequest } from "@xrf/ipc/types/xrf-editor-levels";
import { LEVEL_OBJECT_KINDS, LevelObjectKind, LevelObjectKindEntry } from "@xrf/ipc/types/xrf-level-presentation";

import { ILevelHelperOptions, isLevelHelperOn } from "@/core/level/lib/objects/level-helper-options";

import { ILevelMapRect } from "./level-map-capture";

/**
 * Annotations drawn on a level map, as chosen in its dialog.
 */
export interface ILevelMapAnnotations {
  /** Drawn kinds of level objects, in the order of the kind table. */
  kinds: ReadonlyArray<LevelObjectKind>;
  /** Whether every object is labelled, rather than only smart terrains and level changers. */
  isLabelled: boolean;
}

/**
 * Annotations of a map while the view draws no helpers: none.
 */
export const DEFAULT_LEVEL_MAP_ANNOTATIONS: ILevelMapAnnotations = {
  kinds: [],
  isLabelled: false,
};

/**
 * File extension of a map's annotations, written beside the map or exported alone.
 */
export const LEVEL_MAP_ANNOTATIONS_EXTENSION: string = "svg";

/**
 * Returns the first annotations of a captured map: the kinds whose helpers the view draws, or none while it draws none.
 */
export function toLevelMapAnnotationsOf(helpers: ILevelHelperOptions): ILevelMapAnnotations {
  if (!helpers.isShown) {
    return DEFAULT_LEVEL_MAP_ANNOTATIONS;
  }

  return {
    ...DEFAULT_LEVEL_MAP_ANNOTATIONS,
    kinds: LEVEL_OBJECT_KINDS.filter((entry: LevelObjectKindEntry) => isLevelHelperOn(helpers, entry.kind)).map(
      (entry: LevelObjectKindEntry) => entry.kind
    ),
  };
}

/**
 * Change of several annotation kinds at once, as the switch of a kind group in the dialog makes.
 */
export interface ILevelMapAnnotationKindsChange {
  kinds: ReadonlyArray<LevelObjectKind>;
  isShown: boolean;
}

/**
 * Returns the annotations with kinds switched on or off, in the order of the kind table.
 */
export function toLevelMapAnnotationsWith(
  annotations: ILevelMapAnnotations,
  change: ILevelMapAnnotationKindsChange
): ILevelMapAnnotations {
  const { kinds, isShown } = change;

  return {
    ...annotations,
    kinds: LEVEL_OBJECT_KINDS.map((entry: LevelObjectKindEntry) => entry.kind).filter((kind: LevelObjectKind) =>
      kinds.includes(kind) ? isShown : annotations.kinds.includes(kind)
    ),
  };
}

/**
 * Returns the request that draws a map's annotations beside it.
 *
 * @param annotations - Annotations to draw.
 * @param path - PNG file of the map.
 * @param area - Area that the map covers.
 */
export function toMapAnnotationsWriteRequest(
  annotations: ILevelMapAnnotations,
  path: string,
  area: ILevelMapRect
): MapAnnotationsWriteRequest {
  return {
    path,
    area: { minX: area.minX, minZ: area.minZ, maxX: area.maxX, maxZ: area.maxZ },
    kinds: [...annotations.kinds],
    isLabelled: annotations.isLabelled,
  };
}
