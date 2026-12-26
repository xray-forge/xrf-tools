import { clamp } from "#/clamp";
import { mix } from "#/mix";

/**
 * Point in content or viewport space, as each use states.
 */
export interface IPanZoomPoint {
  x: number;
  y: number;
}

/**
 * Size in pixels, of the content or of its viewport.
 */
export interface IPanZoomSize {
  width: number;
  height: number;
}

/**
 * Rectangle in content or viewport space, as each use states.
 */
export interface IPanZoomRect extends IPanZoomSize {
  x: number;
  y: number;
}

/**
 * Camera of a viewport, as a content point and a scale.
 *
 * It holds a centre rather than a corner offset, so the same camera stays valid when the viewport is resized.
 */
export interface IPanZoomCamera {
  /** Content-space point held at the centre of the viewport. */
  center: IPanZoomPoint;
  /** Viewport pixels per content pixel. */
  scale: number;
}

/**
 * Source of a viewport's camera.
 */
export enum EPanZoomMode {
  /** Content centred and scaled to fit, following the viewport as it changes size. */
  FIT = "fit",
  /** Camera set by panning or zooming, kept until the content is fitted again or replaced. */
  MANUAL = "manual",
}

export type IPanZoomState =
  | { mode: EPanZoomMode.FIT }
  | {
      mode: EPanZoomMode.MANUAL;
      camera: IPanZoomCamera;
    };

/**
 * Initial state of a viewport, which the fit control restores.
 */
export const PAN_ZOOM_FIT: IPanZoomState = { mode: EPanZoomMode.FIT };

/**
 * Placement of the content as the CSS transform `translate(offset) scale(scale)`, with an origin of `0 0`.
 */
export interface IPanZoomTransform {
  scale: number;
  offsetX: number;
  offsetY: number;
}

/**
 * Identity transform, used while a size is unknown.
 */
const PAN_ZOOM_UNPLACED: IPanZoomTransform = { scale: 1, offsetX: 0, offsetY: 0 };

export const PAN_ZOOM_MINIMUM_SCALE: number = 0.1;
export const PAN_ZOOM_MAXIMUM_SCALE: number = 32;

/**
 * Scale factor of one wheel notch.
 */
const WHEEL_STEP: number = 1.2;

/**
 * Limits a scale to the supported range.
 *
 * @param scale - Desired scale, where 1 is one content pixel per viewport pixel.
 * @returns The scale, within {@link PAN_ZOOM_MINIMUM_SCALE} and {@link PAN_ZOOM_MAXIMUM_SCALE}.
 */
export function clampScale(scale: number): number {
  return clamp(scale, PAN_ZOOM_MINIMUM_SCALE, PAN_ZOOM_MAXIMUM_SCALE);
}

/**
 * Creates the state of a viewport the user has moved.
 *
 * @param camera - Camera the gesture produced.
 * @returns The manual state holding that camera.
 */
export function toManualPanZoom(camera: IPanZoomCamera): IPanZoomState {
  return { mode: EPanZoomMode.MANUAL, camera };
}

/**
 * Creates the camera that centres content in a viewport and scales it down to fit.
 *
 * Content smaller than the viewport is never enlarged. The scale is 1 while either size is unknown.
 *
 * @param content - Content size in its own pixels.
 * @param viewport - Viewport size in viewport pixels.
 * @returns The fitted camera, at the content's centre.
 */
export function toFitCamera(content: IPanZoomSize, viewport: IPanZoomSize): IPanZoomCamera {
  const center: IPanZoomPoint = { x: content.width / 2, y: content.height / 2 };

  if (!hasArea(content) || !hasArea(viewport)) {
    return { center, scale: 1 };
  }

  return {
    center,
    scale: clampScale(Math.min(1, viewport.width / content.width, viewport.height / content.height)),
  };
}

/**
 * Returns the camera of a state, computing the fit when it holds none.
 *
 * @param state - State of the viewport.
 * @param content - Content size in its own pixels.
 * @param viewport - Viewport size in viewport pixels.
 * @returns The camera, ready for a gesture to move.
 */
export function resolvePanZoomCamera(
  state: IPanZoomState,
  content: IPanZoomSize,
  viewport: IPanZoomSize
): IPanZoomCamera {
  return state.mode === EPanZoomMode.MANUAL ? state.camera : toFitCamera(content, viewport);
}

/**
 * Computes the transform that places content in a viewport.
 *
 * @param state - State of the viewport.
 * @param content - Content size in its own pixels.
 * @param viewport - Viewport size in viewport pixels.
 * @returns The transform, or the identity while either size is unknown.
 */
export function toPanZoomTransform(
  state: IPanZoomState,
  content: IPanZoomSize,
  viewport: IPanZoomSize
): IPanZoomTransform {
  if (!hasArea(content) || !hasArea(viewport)) {
    return PAN_ZOOM_UNPLACED;
  }

  const camera: IPanZoomCamera = resolvePanZoomCamera(state, content, viewport);

  // The camera's centre lands on the viewport's centre; the transform origin is the content's top left corner.
  return {
    scale: camera.scale,
    offsetX: viewport.width / 2 - camera.center.x * camera.scale,
    offsetY: viewport.height / 2 - camera.center.y * camera.scale,
  };
}

/**
 * Converts a viewport point to content space.
 *
 * @param camera - Camera of the viewport.
 * @param viewport - Viewport size in viewport pixels.
 * @param point - Viewport point, measured from its top left corner.
 * @returns The content-space point under it.
 */
export function toContentPoint(camera: IPanZoomCamera, viewport: IPanZoomSize, point: IPanZoomPoint): IPanZoomPoint {
  return {
    x: camera.center.x + (point.x - viewport.width / 2) / camera.scale,
    y: camera.center.y + (point.y - viewport.height / 2) / camera.scale,
  };
}

/**
 * Converts a content rectangle to viewport space.
 *
 * @param transform - Placement of the content, from {@link toPanZoomTransform}.
 * @param rect - Rectangle in content pixels.
 * @returns The rectangle in viewport pixels.
 */
export function toViewportRect(transform: IPanZoomTransform, rect: IPanZoomRect): IPanZoomRect {
  return {
    x: transform.offsetX + rect.x * transform.scale,
    y: transform.offsetY + rect.y * transform.scale,
    width: rect.width * transform.scale,
    height: rect.height * transform.scale,
  };
}

/**
 * Moves the content without changing its scale.
 *
 * @param camera - Camera of the viewport.
 * @param deltaX - Horizontal movement in viewport pixels.
 * @param deltaY - Vertical movement in viewport pixels.
 * @returns The camera, moved against the drag so the content follows it.
 */
export function panBy(camera: IPanZoomCamera, deltaX: number, deltaY: number): IPanZoomCamera {
  return {
    center: { x: camera.center.x - deltaX / camera.scale, y: camera.center.y - deltaY / camera.scale },
    scale: camera.scale,
  };
}

/**
 * Changes the scale, keeping one content point at the same place on screen.
 *
 * @param camera - Camera of the viewport.
 * @param anchor - Content-space point to hold still, from {@link toContentPoint} for a pointer.
 * @param nextScale - Desired scale, clamped before use.
 * @returns The camera at the new scale.
 */
export function zoomAround(camera: IPanZoomCamera, anchor: IPanZoomPoint, nextScale: number): IPanZoomCamera {
  const scale: number = clampScale(nextScale);
  // The anchor's offset from the centre is fixed in viewport pixels, so in content space it shrinks as the scale grows.
  const ratio: number = camera.scale / scale;

  return {
    center: {
      x: mix(anchor.x, camera.center.x, ratio),
      y: mix(anchor.y, camera.center.y, ratio),
    },
    scale,
  };
}

/**
 * Zooms by one wheel notch at the pointer.
 *
 * @param camera - Camera of the viewport.
 * @param anchor - Content-space point under the pointer, from {@link toContentPoint}.
 * @param delta - Wheel delta; a positive one zooms out.
 * @returns The camera one notch away, anchored on the pointer.
 */
export function zoomByWheel(camera: IPanZoomCamera, anchor: IPanZoomPoint, delta: number): IPanZoomCamera {
  return zoomAround(camera, anchor, delta > 0 ? camera.scale / WHEEL_STEP : camera.scale * WHEEL_STEP);
}

/**
 * Returns whether both dimensions of a size are above zero.
 *
 * @param size - Size to check.
 */
function hasArea(size: IPanZoomSize): boolean {
  return size.width > 0 && size.height > 0;
}
