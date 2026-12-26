import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import {
  describeLevelManualWeatherKey,
  LEVEL_MANUAL_WEATHER_LABELS,
  LEVEL_MANUAL_WEATHER_NEGATED,
} from "@/core/level/lib/weather/level-manual-weather-labels";
import { LEVEL_MANUAL_WEATHER_LIMITS } from "@/core/level/lib/weather/level-manual-weather-limits";
import { TLevelManualWeatherNumberKey } from "@/core/level/lib/weather/level-manual-weather-number-key";

interface ILevelManualWeatherSliderProps extends BaseComponentProps {
  /** Key it sets, within the key's limits; the tooltip shows its config name. */
  field: TLevelManualWeatherNumberKey;
  /** Row label, when the key's own name repeats the section heading. */
  label?: string;
  /** Current keyframe. */
  manual: ILevelManualWeather;
  format: (value: number) => string;
  onEdit: (patch: Partial<ILevelManualWeather>) => void;
}

/**
 * Slider row for one number of the manual keyframe.
 */
export function LevelManualWeatherSlider({
  "data-testid": dataTestId = "level-manual-weather-slider",
  id,
  className,
  field,
  label = LEVEL_MANUAL_WEATHER_LABELS[field],
  manual,
  format,
  onEdit,
}: ILevelManualWeatherSliderProps): ReactElement {
  const sign: number = LEVEL_MANUAL_WEATHER_NEGATED.has(field) ? -1 : 1;

  return (
    <EditorPopoverSliderRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      hint={describeLevelManualWeatherKey(field)}
      value={sign * manual[field]}
      {...LEVEL_MANUAL_WEATHER_LIMITS[field]}
      format={format}
      onChange={(value: number) => onEdit({ [field]: sign * value })}
    />
  );
}
