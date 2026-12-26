// Auto-generated rust bindings. Do not edit it manually.

import { JobOutcome } from "#/types/xrf-job";
import { RenderViewportEvent } from "#/types/xrf-renderer-contract";
import { WorldViewportEvent } from "#/types/xrf-world";

/** Outcome of a level map capture: written whole, or cancelled with nothing written. */
export type CaptureOutcome = {
  outcome: JobOutcome;
  /** Width of the written map, in pixels; 0 when cancelled. */
  width: number;
  height: number;
};

/** Point of a viewport to pick at. */
export type RenderPickRequest = {
  /** Distance from the viewport's left edge, in CSS pixels. */
  x: number | null;
  /** Distance from the viewport's top edge, in CSS pixels. */
  y: number | null;
  /** Whether the pick passes through glass. */
  isThrough: boolean;
};

/** Event a native viewport sends its page, from the renderer or from the world it shows. */
export type ViewportEvent = RenderViewportEvent | WorldViewportEvent;
