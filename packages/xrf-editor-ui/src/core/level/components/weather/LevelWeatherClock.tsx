import { EMPTY_ARRAY } from "@xrf/collections";
import { IThrottledDraft, useThrottledDraft } from "@xrf/react/throttled-draft";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Slider } from "@xrf/ui/form/control";
import { PauseIcon } from "@xrf/ui/icons/pause";
import { PlayArrowIcon } from "@xrf/ui/icons/play-arrow";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback, useMemo } from "react";

import { formatLevelWeatherTime } from "@/core/level/lib/weather/level-weather-time";
import { WEATHER_DAY_LENGTH } from "@/core/level/lib/weather/weather-day";

/**
 * Slider step, in seconds.
 */
const MINUTE: number = 60;

interface ILevelWeatherClockProps extends BaseComponentProps {
  /** Time of day in seconds since midnight. */
  time: number;
  isPlaying: boolean;
  /** Keyframe times marked on the slider, in seconds since midnight. */
  keyframes?: ReadonlyArray<number>;
  isDisabled?: boolean;
  onSeek: (time: number) => void;
  onPlaying: (isPlaying: boolean) => void;
}

/**
 * Clock row with a play button, the time of day and a slider to change it.
 */
export function LevelWeatherClock({
  "data-testid": dataTestId = "level-weather-clock",
  id,
  className,
  time,
  isPlaying,
  keyframes = EMPTY_ARRAY,
  isDisabled = false,
  onSeek,
  onPlaying,
}: ILevelWeatherClockProps): ReactElement {
  const draft: IThrottledDraft = useThrottledDraft(time, MINUTE, onSeek);
  const marks = useMemo(() => keyframes.map((value: number) => ({ value })), [keyframes]);

  const onTogglePlaying = useCallback(() => onPlaying(!isPlaying), [isPlaying, onPlaying]);

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex min-h-7 items-center gap-2", className)}>
      <EditorIconAction
        label={isPlaying ? "Pause" : "Play"}
        description={isPlaying ? "Pause the clock" : "Run the clock"}
        icon={isPlaying ? <PauseIcon /> : <PlayArrowIcon />}
        isDisabled={isDisabled}
        onClick={onTogglePlaying}
      />

      <span className={"shrink-0 font-mono text-xs tabular-nums"}>{formatLevelWeatherTime(draft.value, true)}</span>

      <Slider
        className={"min-w-0 flex-1"}
        size={"small"}
        min={0}
        max={WEATHER_DAY_LENGTH - MINUTE}
        step={MINUTE}
        marks={marks}
        value={draft.value}
        disabled={isDisabled}
        aria-label={"Time of day"}
        getAriaValueText={(value: number) => formatLevelWeatherTime(value)}
        onChange={draft.onChange}
        onChangeCommitted={draft.onChangeCommitted}
      />
    </div>
  );
}
