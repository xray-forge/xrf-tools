import { InjectionToken } from "@wirestate/core";
import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { Nullable } from "@xrf/types";

import { IVisualBumpStatus } from "@/core/visuals/lib/visual-bump";
import { IVisualTextureStatus } from "@/core/visuals/lib/visual-texture";

/**
 * Controls that highlight and hide bones, for a tool that offers them.
 */
export interface IVisualBoneControls {
  /** Name of the bone highlighted in the viewport, or null. */
  highlightedBone: Nullable<string>;
  /** Names of the bones the viewport hides. */
  hiddenBones: ReadonlySet<string>;
  /** Names of the open model's weapon addon bones, each with its own switch. */
  addonBones: Array<string>;
  highlightBone(name: Nullable<string>): void;
  toggleBoneVisibility(name: string): void;
  showAllBones(): void;
}

/**
 * Open visual that the inspection panels show, for any tool.
 *
 * Implementations expose observable state, so a panel re-renders only on the fields it reads.
 */
export interface IVisualInspection {
  /** Description of the open visual, or null when nothing is open. */
  selected: Nullable<SelectedVisualDescription>;
  /** Bones of the open model; empty when nothing is open. */
  bones: Array<VisualBone>;
  /** Status of each submesh's texture, by submesh index. */
  textureStatuses: ReadonlyMap<number, IVisualTextureStatus>;
  /** Status of each submesh's bump pair, by submesh index, only for materials with a located pair. */
  bumpStatuses: ReadonlyMap<number, IVisualBumpStatus>;
  /** Bone controls, or null when the tool offers none. */
  boneControls: Nullable<IVisualBoneControls>;
}

/**
 * Token of the visual that a tool's inspection panels show, bound to the service that holds it.
 *
 * ```ts
 * container: { bindings: [VisualsService, { token: VISUAL_INSPECTION, factory: (it) => it.get(VisualsService) }] }
 * ```
 */
export const VISUAL_INSPECTION: InjectionToken<IVisualInspection> = new InjectionToken<IVisualInspection>(
  "VISUAL_INSPECTION"
);
