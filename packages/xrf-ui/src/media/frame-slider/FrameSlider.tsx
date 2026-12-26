import { ReactElement, useCallback } from "react";

import { BaseComponentProps } from "#/element-types";
import { Slider, sliderClasses } from "#/form/control";

/**
 * Style that removes MUI's easing from the slider's thumb and track.
 */
const PLAYHEAD_TRANSITION = {
  [`& .${sliderClasses.thumb}, & .${sliderClasses.track}`]: { transition: "none" },
} as const;

export interface IFrameSliderProps extends BaseComponentProps {
  /** Number of frames in the timeline; zero disables the slider. */
  frameCount: number;
  /** Current frame, counted from zero. */
  frame: number;
  /** Accessible name, saying what the timeline plays. */
  ariaLabel: string;
  onSeek: (frame: number) => void;
}

/**
 * Slider that shows and moves the current frame of a timeline.
 */
export function FrameSlider({
  "data-testid": dataTestId = "frame-slider",
  id,
  className,
  ariaLabel,
  frameCount,
  frame,
  onSeek,
}: IFrameSliderProps): ReactElement {
  const onChange = useCallback((_: Event, value: number | Array<number>) => onSeek(value as number), [onSeek]);

  return (
    <Slider
      data-testid={dataTestId}
      id={id}
      className={className}
      aria-label={ariaLabel}
      size={"small"}
      min={0}
      max={Math.max(0, frameCount - 1)}
      value={frame}
      disabled={!frameCount}
      sx={PLAYHEAD_TRANSITION}
      onChange={onChange}
    />
  );
}
