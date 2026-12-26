import { RenderFrameRate } from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Frame rate limit of a viewport, in frames a second, or none.
 */
export type TFrameRateLimit = "30" | "60" | "120" | "160" | "none";

/**
 * Frame rate limits offered, kept coarse.
 */
export const FRAME_RATE_LIMITS: ReadonlyArray<TFrameRateLimit> = ["none", "30", "60", "120", "160"];

/**
 * No limit: with vsync, on by default, a viewport draws at the display's refresh rate.
 */
const DEFAULT_FRAME_RATE_LIMIT: TFrameRateLimit = "none";

/**
 * Parses a stored limit, or returns the default when it is not valid.
 */
export function toFrameRateLimit(stored: unknown): TFrameRateLimit {
  return FRAME_RATE_LIMITS.find((limit: TFrameRateLimit) => limit === stored) ?? DEFAULT_FRAME_RATE_LIMIT;
}

/**
 * Converts a limit to the renderer's frame rate.
 *
 * It has no background limit, since the editor never reports that it is in the background.
 *
 * @param limit - Limit chosen in the settings.
 * @param isVsync - Whether a frame waits for the display's refresh.
 */
export function toRenderFrameRate(limit: TFrameRateLimit, isVsync: boolean): RenderFrameRate {
  return { backgroundLimit: null, isVsync, limit: limit === "none" ? null : Number(limit) };
}
