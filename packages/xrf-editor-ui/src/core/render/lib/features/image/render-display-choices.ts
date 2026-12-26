import { formatPercent } from "@xrf/format";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import { FRAME_RATE_LIMITS, TFrameRateLimit } from "@/core/render/lib/settings/device/render-frame-rate-limit";
import {
  ERenderResolution,
  RENDER_OUTPUT_SCALES,
  RENDER_RESOLUTIONS,
} from "@/core/render/lib/settings/device/render-resolution";

/**
 * Options of the frame rate limit.
 */
export const RENDER_FRAME_RATE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<TFrameRateLimit>> = FRAME_RATE_LIMITS.map(
  (value: TFrameRateLimit) => ({ label: value === "none" ? "No cap" : `${value} fps`, value })
);

/**
 * Returns the label of a resolution.
 */
function describeRenderResolution(resolution: ERenderResolution): string {
  switch (resolution) {
    case ERenderResolution.AUTO:
      return "Auto";
    case ERenderResolution.HEIGHT_720:
      return "720p";
    case ERenderResolution.HEIGHT_1080:
      return "1080p";
    case ERenderResolution.HEIGHT_1440:
      return "1440p";
    case ERenderResolution.HEIGHT_2160:
      return "4K";
  }
}

/**
 * Slider bounds of the automatic resolution's scale, in steps of 5%.
 */
export const RENDER_OUTPUT_SCALE_LIMITS: IRenderLimits = {
  min: RENDER_OUTPUT_SCALES.min,
  max: RENDER_OUTPUT_SCALES.max,
  step: 0.05,
};

/**
 * Formats the automatic resolution's scale as a percentage of the viewport's sides.
 */
export function formatOutputScale(scale: number): string {
  return formatPercent(scale);
}

/**
 * Options of the resolution.
 */
export const RENDER_RESOLUTION_OPTIONS: ReadonlyArray<IChoiceFormRowOption<ERenderResolution>> = RENDER_RESOLUTIONS.map(
  (value: ERenderResolution) => ({ label: describeRenderResolution(value), value })
);
