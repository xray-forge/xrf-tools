import { EditorPopoverVectorRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import {
  describeLevelManualWeatherKey,
  LEVEL_MANUAL_WEATHER_LABELS,
} from "@/core/level/lib/weather/level-manual-weather-labels";
import { TLevelManualWeatherVectorKey } from "@/core/level/lib/weather/level-manual-weather-vector-key";
import { toLevelManualWeatherVectorPatch } from "@/core/level/lib/weather/level-weather-vector";

interface ILevelManualWeatherVectorFieldProps extends BaseComponentProps {
  /** Key it sets; the tooltip shows its config name. */
  field: TLevelManualWeatherVectorKey;
  /** Current keyframe. */
  manual: ILevelManualWeather;
  /** Whether the vector is a colour. */
  isColor?: boolean;
  onEdit: (patch: Partial<ILevelManualWeather>) => void;
}

/**
 * Row of number fields for one vector of the manual keyframe, in the engine's units.
 */
export function LevelManualWeatherVectorField({
  "data-testid": dataTestId = "level-manual-weather-vector-field",
  id,
  className,
  field,
  manual,
  isColor,
  onEdit,
}: ILevelManualWeatherVectorFieldProps): ReactElement {
  return (
    <EditorPopoverVectorRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={LEVEL_MANUAL_WEATHER_LABELS[field]}
      description={describeLevelManualWeatherKey(field)}
      value={manual[field]}
      isColor={isColor}
      onChange={(values: Array<number>) => onEdit(toLevelManualWeatherVectorPatch(field, values))}
    />
  );
}
