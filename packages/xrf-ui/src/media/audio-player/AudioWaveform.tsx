import { formatPlaybackTime } from "@xrf/format";
import { clamp, extractPeaks } from "@xrf/math";
import { useElementSize } from "@xrf/react/element-size";
import { Nullable } from "@xrf/types";
import { KeyboardEvent, MouseEvent, ReactElement, useLayoutEffect, useMemo, useRef } from "react";

import { useForkRef } from "#/react/fork-ref";
import { cn } from "#/theme";
import { useColorScheme, useTheme } from "#/theme/styles";

/**
 * Peaks drawn per pixel; one per two pixels keeps short transients without crowding the strip.
 */
const PEAKS_PER_PIXEL: number = 0.5;

/**
 * Time an arrow key seeks by, in seconds.
 */
const SEEK_STEP: number = 5;

interface IAudioWaveformProps {
  /** Loudest sample of each equal stretch of the sound, reduced here to the strip's width; null while unknown. */
  peaks: Nullable<Float32Array>;
  position: number;
  duration: number;
  onSeek: (position: number) => void;
  onTogglePlay: () => void;
}

/**
 * Resizable waveform that seeks by click or keyboard; Space and Enter toggle playback.
 */
export function AudioWaveform({
  peaks: soundPeaks,
  position,
  duration,
  onSeek,
  onTogglePlay,
}: IAudioWaveformProps): ReactElement {
  const theme = useTheme();
  const { colorScheme } = useColorScheme();
  const palette = (colorScheme ? theme.colorSchemes?.[colorScheme]?.palette : null) ?? theme.palette;

  const canvasRef = useRef<Nullable<HTMLCanvasElement>>(null);
  const [measure, size] = useElementSize<HTMLCanvasElement>();

  const length: number = Number.isFinite(duration) ? Math.max(0, duration) : 0;
  const current: number = Number.isFinite(position) ? clamp(position, 0, length) : 0;
  const width: number = size?.width ?? 0;
  const peaks: Nullable<Float32Array> = useMemo(
    () => (soundPeaks && width > 0 ? extractPeaks(soundPeaks, Math.max(1, Math.floor(width * PEAKS_PER_PIXEL))) : null),
    [soundPeaks, width]
  );

  const attach = useForkRef(canvasRef, measure);

  function seek(next: number): void {
    if (length > 0) {
      onSeek(clamp(next, 0, length));
    }
  }

  function onClick(event: MouseEvent<HTMLCanvasElement>): void {
    const bounds: DOMRect = event.currentTarget.getBoundingClientRect();

    if (bounds.width > 0) {
      seek(((event.clientX - bounds.left) / bounds.width) * length);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLCanvasElement>): void {
    switch (event.key) {
      case "ArrowLeft":
      case "ArrowDown":
        event.preventDefault();
        seek(current - SEEK_STEP);
        break;
      case "ArrowRight":
      case "ArrowUp":
        event.preventDefault();
        seek(current + SEEK_STEP);
        break;
      case "Home":
        event.preventDefault();
        seek(0);
        break;
      case "End":
        event.preventDefault();
        seek(length);
        break;
      case " ":
      case "Enter":
        event.preventDefault();
        onTogglePlay();
        break;
    }
  }

  useLayoutEffect(() => {
    const canvas: Nullable<HTMLCanvasElement> = canvasRef.current;
    const context: Nullable<CanvasRenderingContext2D> = canvas?.getContext?.("2d") ?? null;

    if (!canvas || !context || !size) {
      return;
    }

    context.clearRect(0, 0, size.width, size.height);

    const middle: number = size.height / 2;

    if (!peaks?.length) {
      context.fillStyle = palette.divider;
      context.fillRect(0, middle, size.width, 1);

      return;
    }

    const played: number = length ? (current / length) * size.width : 0;

    for (let index = 0; index < peaks.length; index += 1) {
      const x: number = (index / peaks.length) * size.width;
      const magnitude: number = Math.max(1, peaks[index] * middle);

      context.fillStyle = x <= played ? palette.primary.main : palette.text.disabled;
      context.fillRect(x, middle - magnitude, Math.max(1, size.width / peaks.length - 1), magnitude * 2);
    }
  }, [size, peaks, current, length, palette]);

  return (
    <canvas
      aria-label={"Seek"}
      aria-valuemin={0}
      aria-valuemax={length}
      aria-valuenow={current}
      aria-valuetext={`${formatPlaybackTime(current)} of ${formatPlaybackTime(length)}`}
      aria-disabled={length === 0}
      ref={attach}
      className={cn(
        "h-24 w-full cursor-pointer rounded-surface border border-divider bg-inset",
        "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
      )}
      width={size?.width}
      height={size?.height}
      role={"slider"}
      tabIndex={0}
      onClick={onClick}
      onKeyDown={onKeyDown}
    />
  );
}
