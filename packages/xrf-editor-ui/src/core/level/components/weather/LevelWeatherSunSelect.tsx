import { EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ListItemText } from "@xrf/ui/list";
import { MenuItem } from "@xrf/ui/menu";
import { ReactElement } from "react";

import {
  describeLevelManualWeatherKey,
  LEVEL_MANUAL_WEATHER_LABELS,
} from "@/core/level/lib/weather/level-manual-weather-labels";

/**
 * Select value for a keyframe without a sun.
 */
const NONE: string = "";

interface ILevelWeatherSunSelectProps extends BaseComponentProps {
  /** Section of the chosen lens flare, or an empty string for none. */
  value: string;
  /** Sections of the game's lens flares. */
  suns: ReadonlyArray<string>;
  onChange: (sun: string) => void;
}

/**
 * Select of the lens flare a keyframe names in `sun`, which includes the sun's sprite.
 */
export function LevelWeatherSunSelect({
  "data-testid": dataTestId = "level-weather-sun-select",
  id,
  className,
  value,
  suns,
  onChange,
}: ILevelWeatherSunSelectProps): ReactElement {
  return (
    <EditorPopoverSelectRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={LEVEL_MANUAL_WEATHER_LABELS.sun}
      description={describeLevelManualWeatherKey("sun")}
      value={value}
      isDisabled={!suns.length && !value}
      renderValue={(selected: string) => selected || "None"}
      onChange={onChange}
    >
      <MenuItem dense value={NONE}>
        None
      </MenuItem>
      {/* Lens flare missing from the game, kept so the keyframe's value still shows. */}
      {value && !suns.includes(value) ? (
        <MenuItem dense value={value}>
          <ListItemText primary={value} secondary={"not in the game"} />
        </MenuItem>
      ) : null}
      {suns.map((sun: string) => (
        <MenuItem key={sun} dense value={sun}>
          {sun}
        </MenuItem>
      ))}
    </EditorPopoverSelectRow>
  );
}
