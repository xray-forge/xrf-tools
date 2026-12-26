import {
  ELevelObjectGroup,
  ELevelObjectId,
  LEVEL_OBJECT_KINDS,
  LevelObjectGroup,
  LevelObjectId,
  LevelObjectKind,
  LevelObjectKindEntry,
} from "@xrf/ipc/types/xrf-level-presentation";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Group of object kinds with its heading.
 */
export interface ILevelObjectGroupEntry {
  group: LevelObjectGroup;
  label: string;
}

/**
 * Groups of object kinds, in display order.
 */
export const LEVEL_OBJECT_GROUPS: ReadonlyArray<ILevelObjectGroupEntry> = [
  { group: ELevelObjectGroup.SPAWNED, label: "Spawned" },
  { group: ELevelObjectGroup.CHARACTERS, label: "Characters" },
  { group: ELevelObjectGroup.VOLUMES, label: "Logic volumes" },
  { group: ELevelObjectGroup.COVERS, label: "Smart covers" },
  { group: ELevelObjectGroup.PATHS, label: "Paths" },
  { group: ELevelObjectGroup.NAVIGATION, label: "Navigation" },
  { group: ELevelObjectGroup.PLACEMENTS, label: "Placements" },
  { group: ELevelObjectGroup.LIGHTS, label: "Lights" },
];

const KINDS: ReadonlyMap<LevelObjectKind, LevelObjectKindEntry> = new Map(
  LEVEL_OBJECT_KINDS.map((entry: LevelObjectKindEntry) => [entry.kind, entry])
);

/**
 * Returns the kind table row of a level object kind.
 */
export function getLevelObjectKind(kind: LevelObjectKind): LevelObjectKindEntry {
  return KINDS.get(kind) as LevelObjectKindEntry;
}

/**
 * Returns the kinds of a group, in the kind table's order.
 */
export function listLevelObjectGroupKinds(group: LevelObjectGroup): Array<LevelObjectKindEntry> {
  return LEVEL_OBJECT_KINDS.filter((entry: LevelObjectKindEntry) => entry.group === group);
}

/**
 * Returns the id of a level object as a string key for sets, maps and tree rows.
 */
export function toLevelObjectKey(id: LevelObjectId): string {
  switch (id.source) {
    case ELevelObjectId.SPAWN:
      return `spawn:${id.index}`;
    case ELevelObjectId.PATROL:
      return `patrol:${id.path}`;
    case ELevelObjectId.PATROL_POINT:
      return `patrolPoint:${id.path}:${id.point}`;
    case ELevelObjectId.GRAPH_POINT:
      return `graphPoint:${id.vertex}`;
    case ELevelObjectId.PLACEMENT:
      return `placement:${id.file}:${id.index}`;
    case ELevelObjectId.LIGHT:
      return `light:${id.index}`;
    default:
      return assertExhaustive(id);
  }
}

/**
 * Returns the spawn index of a level object, or null for an object that the spawn does not place.
 *
 * The renderer and the world name drawn objects by this index.
 */
export function getLevelSpawnIndex(id: LevelObjectId): Nullable<number> {
  return id.source === ELevelObjectId.SPAWN ? id.index : null;
}
