import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, reaction } from "@wirestate/mobx";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { RenderLevelHit, RenderSelection } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { LevelHoverPick } from "@/core/level/lib/pick/level-hover-pick";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportClick } from "@/core/render/lib/native/viewport/native-viewport-target";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";
import { toLevelEditorPick, toLevelEditorSelection } from "@/tools/xray-level-editor/lib/pick/level-editor-pick";
import { LevelEditorHelpersService } from "@/tools/xray-level-editor/services/level-editor-helpers";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/xray-level-editor/services/level-editor-selection";

/**
 * Request to pick a point in the viewport.
 */
export interface ILevelEditorPickRequest {
  /** Point in CSS pixels from the viewport's top left corner. */
  point: IRenderViewPoint;
  /** Whether the pick passes through glass to what is behind it. */
  isThrough: boolean;
}

/**
 * Selects scene objects by viewport clicks, outlines the selection and tracks the hovered object.
 *
 * Leaving the scene cancels its picks and clears the hover.
 */
@Injectable()
export class LevelEditorPicksService implements INativeViewportBehavior {
  /** Hover picks, one in flight at a time. */
  private readonly hovering: LevelHoverPick = new LevelHoverPick();

  private viewport: Nullable<NativeViewport> = null;

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    private readonly helpersService: LevelEditorHelpersService = inject(LevelEditorHelpersService),
    private readonly selectionService: LevelEditorSelectionService = inject(LevelEditorSelectionService),
    private readonly residencyService: LevelResidencyService = inject(LevelResidencyService)
  ) {}

  /**
   * Selects the scene object under a viewport point, or clears the selection when there is none.
   */
  @LatestFlow()
  public *pick(request: ILevelEditorPickRequest): TFlow {
    const viewport: Nullable<NativeViewport> = this.viewport;
    const { point, isThrough } = request;

    if (!viewport || !this.residencyService.sessionId) {
      return;
    }

    const hit: Nullable<RenderLevelHit> = yield* call(viewport.pick({ x: point.x, y: point.y, isThrough }));

    this.selectionService.select(toLevelEditorPick(hit, this.sceneService.objects.value));
  }

  /**
   * Marks the scene object under a viewport point as hovered, with one pick in flight ({@link LevelHoverPick}).
   *
   * @param point - Point in CSS pixels from the viewport's top left corner, or null to clear the hover.
   */
  @LatestFlow()
  public *hover(point: Nullable<IRenderViewPoint>): TFlow {
    if (!point || !this.viewport || !this.residencyService.sessionId) {
      this.selectionService.noteHovered(null);

      return;
    }

    // The viewport or the scene may be gone by the time the pick starts.
    const hit: Nullable<RenderLevelHit> = yield* this.hovering.pick(point, () =>
      this.residencyService.sessionId ? this.viewport : null
    );

    this.selectionService.noteHovered(toLevelEditorPick(hit, this.sceneService.objects.value));
  }

  /**
   * Picks the clicked point.
   */
  public click(click: INativeViewportClick): void {
    void this.pick({ isThrough: click.isThrough, point: click.point });
  }

  /**
   * Hovers the point where the pointer rests, or nothing while helpers are off.
   *
   * @param point - Point in CSS pixels, or null once the pointer leaves.
   */
  public rest(point: Nullable<IRenderViewPoint>): void {
    void this.hover(this.helpersService.helpers.isShown ? point : null);
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;

    return [
      reaction(
        (): Nullable<RenderSelection> => toLevelEditorSelection(this.selectionService.selectedId),
        (selection: Nullable<RenderSelection>) => viewport.setSelection(selection),
        { equals: comparer.structural, fireImmediately: true }
      ),
      // Clears the hover while helpers are off, so no helper is lifted when they return.
      reaction(
        () => this.helpersService.helpers.isShown,
        (isShown: boolean) => {
          if (!isShown) {
            void this.hover(null);
          }
        }
      ),
      host.onClick((click: INativeViewportClick) => this.click(click)),
      host.onHover((point: Nullable<IRenderViewPoint>) => this.rest(point)),
      this.residencyService.onLeave(this.leave),
      () => this.release(),
    ];
  }

  private release(): void {
    this.leave();
    this.viewport = null;
  }

  /**
   * Cancels the picks of the scene being left and clears the hover.
   */
  @BoundAction()
  private leave(): void {
    cancelFlow(this, "pick");
    cancelFlow(this, "hover");
    this.hovering.reset();
    this.selectionService.noteHovered(null);
  }
}
