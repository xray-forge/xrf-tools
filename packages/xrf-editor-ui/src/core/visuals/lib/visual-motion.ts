import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";

/**
 * Sampling rate of X-Ray motions, in frames per second.
 */
export const MOTION_SAMPLE_FPS: number = 30;

/**
 * Playback speed of a motion played at its sampling rate.
 */
export const MOTION_DEFAULT_SPEED: number = 1;

/**
 * Range of the playback rate, in frames per second. A `setInterval` cannot keep up with more than the maximum.
 */
export const MOTION_MIN_FPS: number = 1;
export const MOTION_MAX_FPS: number = 120;

/**
 * Clamps a playback rate to the supported range.
 *
 * @param fps - Requested rate in frames per second.
 * @returns Rate from {@link MOTION_MIN_FPS} to {@link MOTION_MAX_FPS}.
 */
export function clampMotionFps(fps: number): number {
  return clamp(fps, MOTION_MIN_FPS, MOTION_MAX_FPS);
}

/**
 * Formats the frame count and rate behind a motion's duration.
 *
 * The duration is the frame count over the sampling rate, divided by the declared speed. The text names the speed only
 * when it is not the default. The viewer's playback rate does not change the duration.
 *
 * @param frameCount - Frames of the motion.
 * @param speed - Playback speed the motion declares, or null when unknown.
 */
export function formatMotionTiming(frameCount: number, speed: Nullable<number>): string {
  const sampled: string = `${frameCount} frames at ${MOTION_SAMPLE_FPS} fps`;

  return speed === null || speed === MOTION_DEFAULT_SPEED ? sampled : `${sampled}, played at speed ${speed}`;
}
