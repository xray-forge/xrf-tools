import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ReactElement } from "react";

import { describeSurveyRow } from "@/tools/xray-gamedata-compiler/lib/describe-survey-row";
import { IGamedataSurveyEntry } from "@/tools/xray-gamedata-compiler/lib/survey-entries";

interface IGamedataSurveyRowsProps<T extends string> {
  entries: ReadonlyArray<IGamedataSurveyEntry<T>>;
  /** Keys of the ticked entries. */
  chosen: ReadonlyArray<T>;
  isDisabled: boolean;
  onChange: (chosen: ReadonlyArray<T>) => void;
}

/**
 * Checkboxes of the surveyed kinds or levels, each with the state of its files since the last compile.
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
