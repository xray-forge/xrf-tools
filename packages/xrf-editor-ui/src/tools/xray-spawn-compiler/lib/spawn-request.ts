import { GameSpawnRequest, SpawnListedLevel } from "@xrf/ipc/types/xray-spawn-builder";
import { Nullable } from "@xrf/types";

/**
 * Values of the spawn build form.
 */
export interface ISpawnBuildChoice {
  /** Game data directory with `configs/game_levels.ltx`. */
  gamedata: Nullable<string>;
  /** Directory that contains the built levels' directories. */
  levelsRoot: Nullable<string>;
  /** Directory the spawn is written into. */
  destination: Nullable<string>;
  /** Ticked levels, by directory name, in the game's order. */
  levels: ReadonlyArray<string>;
  /** Level the actor starts on, or null for the one it stands on. */
  start: Nullable<string>;
  /** Name of the spawn, written as `<name>.spawn`. */
  name: string;
  /** Whether a restrictor that cuts an AI map apart fails the build instead of being reported. */
  isSeparatorStrict: boolean;
  /** Whether an existing spawn of the same name may be overwritten. */
  isForced: boolean;
}

/**
 * Form row a problem is shown beside.
 */
export type TSpawnBuildField = "levels" | "start" | "name";

/**
 * Problem that prevents the build, with the form row to change.
 */
export interface ISpawnBuildFinding {
  field: TSpawnBuildField;
  message: string;
}

/**
 * Returns the ticked levels after one checkbox changes, in the listing's order.
 *
 * @param listed - Offered levels, in the game's order.
 * @param levels - Levels ticked before.
 * @param level - Level whose checkbox changed.
 * @param isChecked - Whether it is now ticked.
 * @returns Levels ticked after, by directory name.
 */
export function toggleSpawnLevel(
  listed: ReadonlyArray<SpawnListedLevel>,
  levels: ReadonlyArray<string>,
  level: string,
  isChecked: boolean
): ReadonlyArray<string> {
  return listed
    .map((it: SpawnListedLevel) => it.name)
    .filter((name: string) => (name === level ? isChecked : levels.includes(name)));
}

/**
 * Finds the first problem of the form: no levels, a start level that is not ticked, or a name that is not a plain file
 * name.
 *
 * An existing spawn of the same name is not checked; the build refuses it.
 *
 * @param choice - Values of the form.
 * @returns The problem, or null when the build can run.
 */
export function getSpawnBuildFinding(choice: ISpawnBuildChoice): Nullable<ISpawnBuildFinding> {
  if (choice.levels.length === 0) {
    return { field: "levels", message: "Tick the levels the spawn is built from" };
  }

  if (choice.start !== null && !choice.levels.includes(choice.start)) {
    return { field: "start", message: "The start level is not one of the levels ticked" };
  }

  const name: string = choice.name.trim();

  if (!name) {
    return { field: "name", message: "Name the spawn" };
  }

  if (/[\\/:*?"<>|]/.test(name) || name === "." || name === "..") {
    return { field: "name", message: "Name the spawn as a plain file name, which is written as <name>.spawn" };
  }

  return null;
}

/**
 * Creates the build request of the form.
 *
 * @param choice - Values of the form.
 * @returns The request, or null when a path is missing or {@link getSpawnBuildFinding} finds a problem.
 */
export function toSpawnBuildRequest(choice: ISpawnBuildChoice): Nullable<GameSpawnRequest> {
  if (!choice.gamedata || !choice.levelsRoot || !choice.destination || getSpawnBuildFinding(choice)) {
    return null;
  }

  return {
    gamedata: choice.gamedata,
    levelsRoot: choice.levelsRoot,
    levels: [...choice.levels],
    destination: choice.destination,
    name: choice.name.trim(),
    options: { start: choice.start, isSeparatorStrict: choice.isSeparatorStrict },
    isForced: choice.isForced,
  };
}
