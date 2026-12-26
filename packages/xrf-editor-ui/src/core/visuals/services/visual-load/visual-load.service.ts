import { Injectable } from "@wirestate/core";
import { BoundAction, Computed, flowResult, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { AssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { RenderTextureReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IRenderSurfaceDraw } from "@/core/render/lib/surface/render-surface-draw";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { IVisualRenderSource } from "@/core/visuals/lib/render/visual-render-source";
import { IVisualBumpStatus, toLoadableBumps } from "@/core/visuals/lib/visual-bump";
import { describeVisualSource } from "@/core/visuals/lib/visual-source";
import { createVisualSurfaces } from "@/core/visuals/lib/visual-surface";
import { IVisualTextureStatus } from "@/core/visuals/lib/visual-texture";
import { toVisualBumpStatuses, toVisualTextureStatuses } from "@/core/visuals/lib/visual-texture-report";
import { createVisualViews, IVisualModelViews } from "@/core/visuals/lib/visual-views";

/**
 * Loaded visual: its description and the views made from it.
 */
export interface IOpenVisual {
  selected: SessionSnapshot<SelectedVisualDescription>;
  views: IVisualModelViews;
}

/**
 * Last texture reports of the renderer, with the session they describe.
 */
interface IVisualTextureReports {
  sessionId: SessionId;
  reports: Array<RenderTextureReport>;
}

/**
 * Opens a visual's session and publishes its description for the viewer.
 *
 * The renderer reads the geometry and textures through the session itself, then reports each texture's state.
 */
@Injectable()
export class VisualLoadService implements IVisualRenderSource {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Session and description of the open visual. */
  public readonly selection: SessionRootResource<SelectedVisualDescription> = new SessionRootResource(this.log, {
    subject: "visual",
    close: visualsCommands.closeModel,
    restore: visualsCommands.restoreModel,
  });

  /** Last texture reports of the renderer, possibly for an earlier visual. */
  @Observable()
  private textureReports: Nullable<IVisualTextureReports> = null;

  /**
   * Open visual and its views, with the loading state.
   */
  @Computed()
  public get visual(): AsyncState<IOpenVisual> {
    return this.selection.mapSnapshot((selected: SessionSnapshot<SelectedVisualDescription>): IOpenVisual => {
      const surfaces: Map<number, IRenderSurfaceDraw> = createVisualSurfaces(
        selected.value.description.submeshes,
        selected.value.surfaces
      );

      return { selected, views: createVisualViews(selected.value.description, surfaces) };
    });
  }

  /**
   * Views of the open model, or null when nothing is open.
   */
  @Computed()
  public get model(): Nullable<IVisualModelViews> {
    return this.visual.value?.views ?? null;
  }

  /**
   * Status of each submesh's texture. A located texture is loading until the renderer reports it.
   */
  @Computed()
  public get textureStatuses(): ReadonlyMap<number, IVisualTextureStatus> {
    const selected: Nullable<SelectedVisualDescription> = this.selection.value;

    return selected ? toVisualTextureStatuses(selected, this.reports) : new Map();
  }

  /**
   * Status of each submesh's bump pair, with a state for each half.
   */
  @Computed()
  public get bumpStatuses(): ReadonlyMap<number, IVisualBumpStatus> {
    const selected: Nullable<SelectedVisualDescription> = this.selection.value;

    return selected ? toVisualBumpStatuses(selected, this.reports) : new Map();
  }

  /**
   * Session the renderer reads the visual through, or null when nothing is open.
   */
  @Computed()
  public get sessionId(): Nullable<string> {
    return this.selection.sessionId;
  }

  /**
   * Whether any submesh has a bump pair with both halves located. A dummy pair counts, because it is shaded.
   */
  @Computed()
  public get hasBump(): boolean {
    const selected: Nullable<SelectedVisualDescription> = this.selection.value;

    return Boolean(selected && toLoadableBumps(selected.dependencies.textures, selected.materials).length);
  }

  /**
   * Path or entry of the open visual, or null when nothing is open.
   */
  @Computed()
  public get sourceLabel(): Nullable<string> {
    const selected: Nullable<SelectedVisualDescription> = this.selection.value;

    return selected ? describeVisualSource(selected.source) : null;
  }

  /**
   * Whether the open visual has motions, referenced or embedded.
   */
  @Computed()
  public get hasMotions(): boolean {
    const selected: Nullable<SelectedVisualDescription> = this.selection.value;

    return Boolean(selected && (selected.dependencies.motions.length || selected.description.embeddedMotions.length));
  }

  /**
   * Texture reports of the open visual; empty before the renderer sends them.
   */
  @Computed()
  private get reports(): Array<RenderTextureReport> {
    return this.textureReports?.sessionId === this.selection.sessionId ? this.textureReports.reports : [];
  }

  /**
   * Opens a visual and shows it.
   *
   * @param source - Visual to open.
   * @param roots - Roots searched for the source and its references.
   * @returns Whether the visual opened.
   */
  @BoundAction()
  public open(source: AssetSource, roots: XrayRoots): Promise<boolean> {
    return flowResult(this.selection.open(describeVisualSource(source), visualsCommands.openModel, source, roots));
  }

  /**
   * Restores the visual the backend still holds; does nothing while one is open.
   */
  @BoundAction()
  public restore(): Promise<void> {
    return flowResult(this.selection.restore());
  }

  /**
   * Closes the open visual, without clearing one opened later.
   */
  @BoundAction()
  public async close(): Promise<void> {
    await flowResult(this.selection.close());
  }

  /**
   * Cancels pending loads and releases the open visual.
   */
  @BoundAction()
  public clear(): void {
    this.selection.release();
  }

  /**
   * Stores the renderer's texture reports, unless they describe a visual since replaced.
   *
   * @param sessionId - Session the renderer drew.
   * @param reports - State of every texture the visual samples.
   */
  @BoundAction()
  public noteTextures(sessionId: string, reports: Array<RenderTextureReport>): void {
    if (this.selection.sessionId === sessionId) {
      this.textureReports = { sessionId, reports };
    }
  }
}
