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
import { toLevelEditorPick, toLevelEditorSelection } from "@/tools/level-editor/lib/pick/level-editor-pick";
import { LevelEditorHelpersService } from "@/tools/level-editor/services/level-editor-helpers";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/level-editor/services/level-editor-selection";

/** A viewport pick. */
export interface ILevelEditorPickRequest {
  /** In css pixels from the viewport's top left corner. */
  point: IRenderViewPoint;
  /** Whether the pick passes through glass to what stands behind it. */
  isThrough: boolean;
}

/**
 * Viewport clicks and hovers on the open scene: selection, its outline, and the hovered object, all let go with the
 * scene they were asked of.
 */
@Injectable()
export class LevelEditorPicksService implements INativeViewportBehavior {
  /** The pointer's picks, one in flight at a time. */
  private readonly hovering: LevelHoverPick = new LevelHoverPick();

  private viewport: Nullable<NativeViewport> = null;

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    private readonly helpersService: LevelEditorHelpersService = inject(LevelEditorHelpersService),
    private readonly selectionService: LevelEditorSelectionService = inject(LevelEditorSelectionService),
    private readonly residencyService: LevelResidencyService = inject(LevelResidencyService)
  ) {}

  /**
   * Selects the listed scene object under a viewport point, or nothing. Letting go of the scene meanwhile cancels it.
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
   * Notes the scene object under a viewport point as hovered, one pick in flight at a time ({@link LevelHoverPick}).
   *
   * @param point - In css pixels from the viewport's top left corner; null for nothing hovered.
   */
  @LatestFlow()
  public *hover(point: Nullable<IRenderViewPoint>): TFlow {
    if (!point || !this.viewport || !this.residencyService.sessionId) {
      this.selectionService.noteHovered(null);

      return;
    }

    // The pick in flight may have outlived the viewport or the scene it was asked of.
    const hit: Nullable<RenderLevelHit> = yield* this.hovering.pick(point, () =>
      this.residencyService.sessionId ? this.viewport : null
    );

    this.selectionService.noteHovered(toLevelEditorPick(hit, this.sceneService.objects.value));
  }

  /** Picks where the viewport is clicked. */
  public click(click: INativeViewportClick): void {
    void this.pick({ isThrough: click.isThrough, point: click.point });
  }

  /**
   * Hovers where the pointer rests while helpers are drawn, and nothing otherwise.
   *
   * @param point - Null once the pointer leaves.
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
      // Nothing is hovered while helpers are off, so none is lifted the moment they come back.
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

  /** Cancels the picks asked of the scene shown, which name it alone, and clears its hover. */
  @BoundAction()
  private leave(): void {
    cancelFlow(this, "pick");
    cancelFlow(this, "hover");
    this.hovering.reset();
    this.selectionService.noteHovered(null);
  }
}
