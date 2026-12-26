import { Nullable } from "@xrf/types";
import { EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ListItemText } from "@xrf/ui/list";
import { MenuItem } from "@xrf/ui/menu";
import { ReactElement } from "react";

import {
  formatLevelWeatherFindings,
  formatLevelWeatherKeyframes,
  ILevelWeatherCycleChoice,
} from "@/core/level/lib/weather/level-weather-cycle-choice";

interface ILevelWeatherCycleSelectProps extends BaseComponentProps {
  cycles: ReadonlyArray<ILevelWeatherCycleChoice>;
  /** Chosen cycle, or null for none. */
  selected: Nullable<string>;
  /** Cycle being read, or null. */
  reading: Nullable<string>;
  onSelect: (name: string) => void;
}

/**
 * Select of the weather cycles the level can play, those its own weather names first and marked.
 *
 * While a cycle is read, the select is disabled and names it.
 */
export function LevelWeatherCycleSelect({
  "data-testid": dataTestId = "level-weather-cycle-select",
  id,
  className,
  cycles,
  selected,
  reading,
  onSelect,
}: ILevelWeatherCycleSelectProps): ReactElement {
  return (
    <EditorPopoverSelectRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Cycle"}
      value={selected ?? ""}
      isDisabled={reading !== null || !cycles.length}
      renderValue={(value: string) => (reading ? `Reading ${reading}…` : value)}
      onChange={onSelect}
    >
      {cycles.map((cycle: ILevelWeatherCycleChoice) => (
        <MenuItem key={cycle.name} dense value={cycle.name}>
          <ListItemText
            primary={cycle.isOffered ? `${cycle.name} · level` : cycle.name}
            secondary={[
              formatLevelWeatherKeyframes(cycle.keyframes),
              ...cycle.states,
              formatLevelWeatherFindings(cycle.findings),
            ]
              .filter(Boolean)
              .join(" · ")}
          />
        </MenuItem>
      ))}
    </EditorPopoverSelectRow>
  );
}
