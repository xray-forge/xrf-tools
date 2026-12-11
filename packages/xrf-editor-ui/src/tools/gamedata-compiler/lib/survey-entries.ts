import { AssetRule, GamedataSurvey, GamedataSurveyRow } from "@xrf/ipc/types/xrf-asset-pipeline";
import { Optional } from "@xrf/types";

import { ASSET_RULE_LABELS, ASSET_RULES } from "@/core/gamedata/lib/asset-rules";

/** One kind or level of a survey, as a box offers it: what a compile names it by, what the box says, and its state. */
export interface IGamedataSurveyEntry<T extends string> {
  key: T;
  label: string;
  row: GamedataSurveyRow;
}

/**
 * @param survey - How the rawdata stands against the gamedata.
 * @returns One entry per kind the rawdata holds, in the order a compile builds them.
 */
export function listKindEntries(survey: GamedataSurvey): Array<IGamedataSurveyEntry<AssetRule>> {
  return ASSET_RULES.flatMap((rule: AssetRule) => {
    const row: Optional<GamedataSurveyRow> = survey.kinds[rule];

    return row ? [{ key: rule, label: ASSET_RULE_LABELS[rule], row }] : [];
  });
}

/**
 * @param survey - How the rawdata stands against the gamedata.
 * @returns One entry per level the rawdata holds, by name.
 */
export function listLevelEntries(survey: GamedataSurvey): Array<IGamedataSurveyEntry<string>> {
  return Object.entries(survey.levels)
    .sort(([first], [second]) => first.localeCompare(second))
    .map(([name, row]: [string, GamedataSurveyRow]) => ({ key: name, label: name, row }));
}

/**
 * @param chosen - The keys ticked.
 * @param entries - The entries a survey shows.
 * @returns The keys of `chosen` the survey still shows; `chosen` itself where it shows all of them, so a survey read
 *   again changes nothing.
 */
export function keepShown<T extends string>(
  chosen: ReadonlyArray<T>,
  entries: ReadonlyArray<IGamedataSurveyEntry<T>>
): ReadonlyArray<T> {
  const shown: ReadonlyArray<T> = chosen.filter((key: T) =>
    entries.some((entry: IGamedataSurveyEntry<T>) => entry.key === key)
  );

  return shown.length === chosen.length ? chosen : shown;
}
