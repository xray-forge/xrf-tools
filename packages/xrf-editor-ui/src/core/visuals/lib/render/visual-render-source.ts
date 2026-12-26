import { InjectionToken } from "@wirestate/core";
import { Nullable } from "@xrf/types";

import { IVisualModelViews } from "@/core/visuals/lib/visual-views";

/**
 * Pose of a model: a frame of one of its motions, which the renderer bakes itself.
 */
export interface IVisualPose {
  /** Name of the playing motion, or null for the bind pose. */
  motion: Nullable<string>;
  /** Frame of the motion. */
  frame: number;
}

/**
 * Bind pose, used by a tool that plays no motions.
 */
export const BIND_POSE: IVisualPose = { frame: 0, motion: null };

/**
 * Model that a viewport draws, for any tool.
 */
export interface IVisualRenderSource {
  /** Session the renderer reads the model through, or null when nothing is open. */
  sessionId: Nullable<string>;
  /** Views of the open model, or null when nothing is open. */
  model: Nullable<IVisualModelViews>;
  /** Whether any submesh has a bump pair with both halves located. */
  hasBump: boolean;
  /** Pose of the model; absent when the tool plays no motions. */
  pose?: IVisualPose;
  /** Position of the highlighted joint; absent when the tool highlights none. */
  highlightedJoint?: Nullable<[number, number, number]>;
  /** Indices of the hidden bones, including their descendants. */
  hiddenBoneIndices?: ReadonlySet<number>;
}

/**
 * Token of the model that the tool's viewport draws.
 */
export const VISUAL_RENDER_SOURCE: InjectionToken<IVisualRenderSource> = new InjectionToken<IVisualRenderSource>(
  "VISUAL_RENDER_SOURCE"
);
