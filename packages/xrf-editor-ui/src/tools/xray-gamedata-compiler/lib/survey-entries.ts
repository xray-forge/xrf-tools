import { AssetRule, GamedataSurvey, GamedataSurveyRow } from "@xrf/ipc/types/xray-asset-pipeline";
import { Optional } from "@xrf/types";

import { ASSET_RULE_LABELS, ASSET_RULES } from "@/core/gamedata/lib/asset-rules";

/**
 * Kind or level of a survey as a checkbox: its key in a compile request, its label and its state.
 */
export interface IGamedataSurveyEntry<T extends string> {
  key: T;
  label: string;
  row: GamedataSurveyRow;
}

/**
 * Lists the kinds that the rawdata holds, in the order a compile builds them.
 */
export function listKindEntries(survey: GamedataSurvey): Array<IGamedataSurveyEntry<AssetRule>> {
  return ASSET_RULES.flatMap((rule: AssetRule) => {
    const row: Optional<GamedataSurveyRow> = survey.kinds[rule];

    return row ? [{ key: rule, label: ASSET_RULE_LABELS[rule], row }] : [];
  });
}

/**
 * Lists the levels that the rawdata holds, by name.
 */
export function listLevelEntries(survey: GamedataSurvey): Array<IGamedataSurveyEntry<string>> {
  return Object.entries(survey.levels)
    .sort(([first], [second]) => first.localeCompare(second))
    .map(([name, row]: [string, GamedataSurveyRow]) => ({ key: name, label: name, row }));
}

/**
 * Drops the ticked keys that a survey no longer shows.
 *
 * @param chosen - Ticked keys.
 * @param entries - Entries of the survey.
 * @returns The remaining keys, or `chosen` itself when all of them are shown, so an unchanged survey changes nothing.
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
