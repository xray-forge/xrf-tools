import { formatNumber } from "@xrf/format";
import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { ReactElement, useCallback } from "react";

import { ILevelConsoleProfile } from "@/core/level/lib/console-profile/level-console-profile";
import { ELevelConsoleFieldOff } from "@/tools/level-viewer/lib/console-profile/level-console-field-off";
import { ILevelConsoleField } from "@/tools/level-viewer/lib/console-profile/level-console-fields";

export interface ILevelConsoleSlidersProps {
  /** The sliders, each a number of the console profile. */
  fields: ReadonlyArray<ILevelConsoleField>;
  /** The console profile they read and edit. */
  consoleProfile: ILevelConsoleProfile;
  /** Whether the lighting is linear, which leaves the engine's own tonemap off. */
  isLinear: boolean;
  /** Whether linear lighting stands at real-world levels, which leave the game's flat ambient off too. */
  isPhysicalLevels: boolean;
  /** Whether every one is off, as where another mode draws in place of what they set. */
  isDisabled?: boolean;
  /** Takes the console profile a slider edited. */
  onEdit: (consoleProfile: ILevelConsoleProfile) => void;
}

/** A run of the console profile's sliders, each off where what it sets is not read. */
export function LevelConsoleSliders({
  fields,
  consoleProfile,
  isLinear,
  isPhysicalLevels,
  isDisabled = false,
  onEdit,
}: ILevelConsoleSlidersProps): ReactElement {
  const isOff = useCallback(
    (field: ILevelConsoleField): boolean => {
      switch (field.offUnder) {
        case ELevelConsoleFieldOff.PHYSICAL_LIGHT:
          return isLinear;
        case ELevelConsoleFieldOff.PHYSICAL_LEVELS:
          return isPhysicalLevels;
        default:
          return false;
      }
    },
    [isLinear, isPhysicalLevels]
  );

  const onFormat = useCallback((value: number): string => formatNumber(value, 2), []);

  return (
    <div className={"flex flex-col gap-1"}>
      {fields.map((field: ILevelConsoleField) => (
        <EditorPopoverSliderRow
          key={field.label}
          label={field.label}
          value={field.read(consoleProfile)}
          min={field.min}
          max={field.max}
          step={field.step}
          isDisabled={isDisabled || isOff(field)}
          format={field.format ?? onFormat}
          onChange={(value: number) => onEdit(field.write(consoleProfile, value))}
        />
      ))}
    </div>
  );
}
