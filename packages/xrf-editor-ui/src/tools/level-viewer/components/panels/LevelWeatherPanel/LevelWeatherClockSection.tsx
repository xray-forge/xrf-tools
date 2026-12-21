import { WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverCheckboxRow, EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { LevelWeatherTime } from "@/core/level/components/weather/LevelWeatherTime";
import { ILevelWeatherControl } from "@/core/level/lib/weather/level-weather-control";

interface ILevelWeatherClockSectionProps extends BaseComponentProps {
  /** Seconds since midnight. */
  time: number;
  /** Every keyframe's time, which the slider marks. */
  keyframes: ReadonlyArray<number>;
  /** Where the renderer's weather stood when it last reported, or null before it has. */
  report: Nullable<WorldWeatherReport>;
  control: ILevelWeatherControl;
  /** Whether the extended engine's sun table stands the sun, as it does on its engine for a game that has one. */
  isSunTabled: boolean;
  /** Whether the keyframe set by hand lights the level, standing the sun by its own angles. */
  isManual: boolean;
  onSeek: (time: number) => void;
  onPlaying: (isPlaying: boolean) => void;
  onFactor: (factor: number) => void;
  onDynamicSun: (isDynamicSun: boolean) => void;
}

/**
 * The time of day, as the Weather popover's `LevelWeatherTime` shows it, and the sun's position for it.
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
