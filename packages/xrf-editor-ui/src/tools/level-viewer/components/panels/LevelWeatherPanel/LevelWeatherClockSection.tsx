import { WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverCheckboxRow, EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { LevelWeatherTime } from "@/core/level/components/weather/LevelWeatherTime";
import { ILevelWeatherControl } from "@/core/level/lib/weather/level-weather-control";

interface ILevelWeatherClockSectionProps extends BaseComponentProps {
  /** Time of day in seconds since midnight. */
  time: number;
  /** Keyframe times marked on the slider, in seconds since midnight. */
  keyframes: ReadonlyArray<number>;
  /** Last weather report of the renderer, or null before the first. */
  report: Nullable<WorldWeatherReport>;
  control: ILevelWeatherControl;
  /** Whether the game's sun table positions the sun, as on the extended engine for a game that has one. */
  isSunTabled: boolean;
  /** Whether the manual keyframe lights the level, which sets the sun's angles itself. */
  isManual: boolean;
  onSeek: (time: number) => void;
  onPlaying: (isPlaying: boolean) => void;
  onFactor: (factor: number) => void;
  onDynamicSun: (isDynamicSun: boolean) => void;
}

/**
 * Time of day, as in the Weather popover, and the source of the sun's position.
 */
export function LevelWeatherClockSection({
  "data-testid": dataTestId = "level-weather-clock-section",
  id,
  className,
  time,
  keyframes,
  report,
  control,
  isSunTabled,
  isManual,
  onSeek,
  onPlaying,
  onFactor,
  onDynamicSun,
}: ILevelWeatherClockSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Time"}>
      <LevelWeatherTime
        time={time}
        keyframes={keyframes}
        report={report}
        control={control}
        onSeek={onSeek}
        onPlaying={onPlaying}
        onFactor={onFactor}
      />

      {isSunTabled ? (
        <EditorPopoverNote>
          {isManual
            ? "The keyframe set by hand stands the sun by its own angles."
            : "The sun stands by the game's sun table, hour by hour."}
        </EditorPopoverNote>
      ) : (
        <>
          <EditorPopoverCheckboxRow
            label={"Dynamic sun"}
            description={
              control.isDynamicSun
                ? "Computed for the time of day, as the vanilla engine does by default."
                : "At the angles the keyframes write."
            }
            isChecked={control.isDynamicSun && !isManual}
            isDisabled={isManual}
            onChange={onDynamicSun}
          />

          {isManual ? (
            <EditorPopoverNote>The keyframe set by hand stands the sun by its own angles.</EditorPopoverNote>
          ) : null}
        </>
      )}
    </EditorPanelSection>
  );
}
