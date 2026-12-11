import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ReactElement } from "react";

import { describeSurveyRow } from "@/tools/gamedata-compiler/lib/describe-survey-row";
import { IGamedataSurveyEntry } from "@/tools/gamedata-compiler/lib/survey-entries";

interface IGamedataSurveyRowsProps<T extends string> {
  entries: ReadonlyArray<IGamedataSurveyEntry<T>>;
  /** The entries ticked, by key. */
  chosen: ReadonlyArray<T>;
  isDisabled: boolean;
  onChange: (chosen: ReadonlyArray<T>) => void;
}

/**
 * One box per kind or level, each described by how its files stand against the last compile.
 */
export function GamedataSurveyRows<T extends string>({
  entries,
  chosen,
  isDisabled,
  onChange,
}: IGamedataSurveyRowsProps<T>): ReactElement {
  return (
    <>
      {entries.map((entry: IGamedataSurveyEntry<T>) => (
        <CheckboxFormRow
          key={entry.key}
          label={entry.label}
          description={describeSurveyRow(entry.row)}
          isChecked={chosen.includes(entry.key)}
          isDisabled={isDisabled}
          onChange={(isChecked: boolean) =>
            onChange(isChecked ? [...chosen, entry.key] : chosen.filter((key: T) => key !== entry.key))
          }
        />
      ))}
    </>
  );
}
