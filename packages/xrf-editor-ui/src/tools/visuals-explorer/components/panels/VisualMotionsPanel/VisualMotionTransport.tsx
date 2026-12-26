import { useInjection } from "@wirestate/react";
import { formatDuration } from "@xrf/format";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorToolbarSeparator } from "@xrf/ui/editor/toolbar";
import { EditorViewToggle } from "@xrf/ui/editor/view-toggle";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { PauseIcon } from "@xrf/ui/icons/pause";
import { PlayArrowIcon } from "@xrf/ui/icons/play-arrow";
import { RepeatIcon } from "@xrf/ui/icons/repeat";
import { FrameSlider } from "@xrf/ui/media/frame-slider";
import { Tooltip } from "@xrf/ui/overlay";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback } from "react";

import { MotionPlaybackRate } from "@/core/visuals/components/preview";
import { formatMotionTiming } from "@/core/visuals/lib/visual-motion";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";

/**
 * Playback controls of the posed motion: its frame, looping and the rate.
 */
export function VisualMotionTransport({
  "data-testid": dataTestId = "visual-motion-transport",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const service: VisualMotionService = useInjection(VisualMotionService);

  const frames: number = service.frameCount;
  const duration: Nullable<number> = service.posed.value?.duration ?? null;
  const speed: Nullable<number> = service.posed.value?.speed ?? null;

  const onTogglePlay = useCallback(() => (service.isPlaying ? service.pause() : service.play()), [service]);

  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <div className={"flex items-center gap-2"}>
        <EditorIconAction
          label={service.isPlaying ? "Pause" : "Play"}
          description={service.isPlaying ? "Pause playback" : "Start playback"}
          icon={service.isPlaying ? <PauseIcon /> : <PlayArrowIcon />}
          isDisabled={!frames}
          onClick={onTogglePlay}
        />

        <FrameSlider
          ariaLabel={"Motion frame"}
          className={"mx-2"}
          frameCount={frames}
          frame={service.frame}
          onSeek={service.seek}
        />
      </div>

      <div className={"flex items-center gap-1"}>
        <Tooltip title={frames ? formatMotionTiming(frames, speed) : ""}>
          <Typography className={"grow text-text-secondary"} variant={"caption"}>
            {frames ? `${service.frame + 1} / ${frames}` : "0 / 0"}
            {duration ? ` · ${formatDuration(Math.round(duration * 1000))}` : ""}
          </Typography>
        </Tooltip>

        <EditorToolbarSeparator />

        <EditorViewToggle
          label={"Loop"}
          description={service.isLooping ? "Looping" : "Play once"}
          icon={<RepeatIcon />}
          isOn={service.isLooping}
          onToggle={service.toggleLoop}
        />

        <MotionPlaybackRate fps={service.fps} onChange={service.setFps} />
      </div>

      {service.posed.error ? (
        <Typography className={"break-words text-error"} variant={"caption"}>
          {service.posed.error.message}
        </Typography>
      ) : null}
    </div>
  );
}
