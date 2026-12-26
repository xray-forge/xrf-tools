import { Computed } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { Nullable } from "@xrf/types";

import { IVisualBoneControls, IVisualInspection } from "@/core/visuals/components/panels/visual-inspection";
import { IVisualBumpStatus } from "@/core/visuals/lib/visual-bump";
import { IVisualTextureStatus } from "@/core/visuals/lib/visual-texture";
import { IVisualModelViews } from "@/core/visuals/lib/visual-views";
import { IOpenVisual, VisualLoadService } from "@/core/visuals/services/visual-load";

/**
 * Base service of a tool that inspects a visual, forwarding the loader's state to the panels.
 *
 * Source roots, pose and bone controls belong to the tool's own service.
 */
export abstract class VisualInspectionService implements IVisualInspection {
  protected constructor(protected readonly loadService: VisualLoadService) {}

  /**
   * Returns the bone controls, or null when the tool offers none.
   */
  public abstract get boneControls(): Nullable<IVisualBoneControls>;

  /**
   * Open visual with its loading state.
   */
  @Computed()
  public get visual(): AsyncState<IOpenVisual> {
    return this.loadService.visual;
  }

  @Computed()
  public get model(): Nullable<IVisualModelViews> {
    return this.loadService.model;
  }

  @Computed()
  public get textureStatuses(): ReadonlyMap<number, IVisualTextureStatus> {
    return this.loadService.textureStatuses;
  }

  @Computed()
  public get sessionId(): Nullable<string> {
    return this.loadService.sessionId;
  }

  @Computed()
  public get hasBump(): boolean {
    return this.loadService.hasBump;
  }

  @Computed()
  public get bumpStatuses(): ReadonlyMap<number, IVisualBumpStatus> {
    return this.loadService.bumpStatuses;
  }

  @Computed()
  public get sourceLabel(): Nullable<string> {
    return this.loadService.sourceLabel;
  }

  @Computed()
  public get hasMotions(): boolean {
    return this.loadService.hasMotions;
  }

  /**
   * Description of the open visual, or null when nothing is open.
   */
  @Computed()
  public get selected(): Nullable<SelectedVisualDescription> {
    return this.visual.value?.selected.value ?? null;
  }

  /**
   * Bones of the open model; empty when nothing is open.
   */
  @Computed()
  public get bones(): Array<VisualBone> {
    return this.selected?.description.bones ?? [];
  }
}
