import { ELevelObjectKind, LevelObjectKind } from "@xrf/ipc/types/xrf-level-presentation";
import { Maybe, Nullable } from "@xrf/types";

/**
 * View option that shows one kind of modelled level object.
 */
export type TLevelVisibleOption = "isSpawnedProps" | "isSpawnedItems" | "isSpawnedWeapons" | "isSpawnedLamps";

/**
 * Object kind drawn as a model, with its visibility option.
 */
export interface ILevelVisibleKindEntry {
  kind: LevelObjectKind;
  /** View option that shows the kind. */
  option: TLevelVisibleOption;
}

/**
 * Change of several visibility options.
 */
export interface ILevelVisibleOptionsChange {
  options: ReadonlyArray<TLevelVisibleOption>;
  isOn: boolean;
}

/**
 * Kinds drawn as models, in the kind table's order.
 */
export const LEVEL_VISIBLE_KINDS: ReadonlyArray<ILevelVisibleKindEntry> = [
  { kind: ELevelObjectKind.PROPS, option: "isSpawnedProps" },
  { kind: ELevelObjectKind.ITEMS, option: "isSpawnedItems" },
  { kind: ELevelObjectKind.WEAPONS, option: "isSpawnedWeapons" },
  { kind: ELevelObjectKind.LAMPS, option: "isSpawnedLamps" },
];

/**
 * Returns the visibility option of a kind, or null for a kind without a model.
 */
export function getLevelVisibleOption(kind: LevelObjectKind): Nullable<TLevelVisibleOption> {
  const entry: Maybe<ILevelVisibleKindEntry> = LEVEL_VISIBLE_KINDS.find(
    (it: ILevelVisibleKindEntry) => it.kind === kind
  );

  return entry?.option ?? null;
}
