import { RenderViewOutput } from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Resolution of a frame before it is put into its viewport: the viewport's size times a scale, or a height in its
 * shape.
 */
export enum ERenderResolution {
  /** Viewport's own size times the output scale. */
  AUTO = "auto",
  HEIGHT_720 = "720",
  HEIGHT_1080 = "1080",
  HEIGHT_1440 = "1440",
  HEIGHT_2160 = "2160",
}

/**
 * Resolutions offered.
 */
export const RENDER_RESOLUTIONS: ReadonlyArray<ERenderResolution> = [
  ERenderResolution.AUTO,
  ERenderResolution.HEIGHT_720,
  ERenderResolution.HEIGHT_1080,
  ERenderResolution.HEIGHT_1440,
  ERenderResolution.HEIGHT_2160,
];

/**
 * Resolution used when none is stored.
 */
const DEFAULT_RENDER_RESOLUTION: ERenderResolution = ERenderResolution.AUTO;

/**
 * Bounds and default of the automatic resolution's scale, a share of the viewport's sides.
 */
export const RENDER_OUTPUT_SCALES = { min: 0.5, max: 2, initial: 1 } as const;

/**
 * Size a view resolves its frame at: a height, or a share of the viewport's sides.
 */
export type TRenderOutput = Pick<RenderViewOutput, "outputHeight" | "outputScale">;

/**
 * Output at the viewport's own size.
 */
export const NATIVE_RENDER_OUTPUT: TRenderOutput = { outputHeight: null, outputScale: 1 };

/**
 * Parses a stored resolution, or returns the default when it is not valid.
 */
export function toRenderResolution(stored: unknown): ERenderResolution {
  return RENDER_RESOLUTIONS.find((resolution: ERenderResolution) => resolution === stored) ?? DEFAULT_RENDER_RESOLUTION;
}

/**
 * Parses a stored output scale, or returns the default when it is not in range.
 */
export function toRenderOutputScale(stored: unknown): number {
  const scale: number = typeof stored === "string" ? Number(stored) : Number.NaN;

  return scale >= RENDER_OUTPUT_SCALES.min && scale <= RENDER_OUTPUT_SCALES.max ? scale : RENDER_OUTPUT_SCALES.initial;
}

/**
 * Converts the settings' resolution to the output of a native viewport.
 *
 * @param resolution - Resolution chosen in the settings.
 * @param scale - Share of the viewport's sides, used only by the automatic resolution.
 */
export function toRenderOutput(resolution: ERenderResolution, scale: number): TRenderOutput {
  return resolution === ERenderResolution.AUTO
    ? { outputHeight: null, outputScale: scale }
    : { outputHeight: Number(resolution), outputScale: 1 };
}
