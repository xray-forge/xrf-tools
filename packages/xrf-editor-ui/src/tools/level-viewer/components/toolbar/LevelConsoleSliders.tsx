import { formatNumber } from "@xrf/format";
import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { ReactElement, useCallback } from "react";

import { ILevelConsoleProfile } from "@/core/level/lib/console-profile/level-console-profile";
import { ELevelConsoleFieldOff } from "@/tools/level-viewer/lib/console-profile/level-console-field-off";
import { ILevelConsoleField } from "@/tools/level-viewer/lib/console-profile/level-console-fields";

export interface ILevelConsoleSlidersProps {
  /** Numbers of the console profile to show. */
  fields: ReadonlyArray<ILevelConsoleField>;
  /** Console profile the sliders read and edit. */
  consoleProfile: ILevelConsoleProfile;
  /** Whether the lighting is linear, which disables the engine's tonemap. */
  isLinear: boolean;
  /** Whether linear lighting uses real-world levels, which also disables the game's flat ambient. */
  isPhysicalLevels: boolean;
  /** Whether all sliders are disabled, as while another mode replaces what they set. */
  isDisabled?: boolean;
  /** Called with the edited console profile. */
  onEdit: (consoleProfile: ILevelConsoleProfile) => void;
}

/**
 * Sliders for numbers of the console profile, each disabled while the lighting mode ignores it.
 */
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
