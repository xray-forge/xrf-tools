import { SpawnListedLevel } from "@xrf/ipc/types/xray-spawn-builder";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ReactElement } from "react";

import { toggleSpawnLevel } from "@/tools/xray-spawn-compiler/lib/spawn-request";

interface ISpawnLevelRowsProps {
  /** Levels built in the levels directory, in the game's order. */
  levels: ReadonlyArray<SpawnListedLevel>;
  /** Ticked levels, by directory name. */
  chosen: ReadonlyArray<string>;
  isDisabled: boolean;
  onChange: (chosen: ReadonlyArray<string>) => void;
}

/**
 * Checkboxes of the built levels, each described by its id and caption in the game.
 */
export function SpawnLevelRows({ levels, chosen, isDisabled, onChange }: ISpawnLevelRowsProps): ReactElement {
  return (
    <>
      {levels.map((level: SpawnListedLevel) => (
        <CheckboxFormRow
          key={level.name}
          label={level.name}
          description={`Level ${level.id}, connected to as '${level.caption}'`}
          isChecked={chosen.includes(level.name)}
          isDisabled={isDisabled}
          onChange={(isChecked: boolean) => onChange(toggleSpawnLevel(levels, chosen, level.name, isChecked))}
        />
      ))}
    </>
  );
}
