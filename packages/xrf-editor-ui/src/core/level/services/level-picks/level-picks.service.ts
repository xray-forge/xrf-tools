import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, reaction } from "@wirestate/mobx";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { RenderLevelHit } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { toLevelFocusDistance } from "@/core/level/lib/features/level-feature-options";
import { LevelHoverPick } from "@/core/level/lib/pick/level-hover-pick";
import {
  ELevelPick,
  ILevelPickParts,
  relocateLevelObjects,
  relocateLevelPick,
  TLevelPick,
  toLevelPick,
} from "@/core/level/lib/pick/level-pick";
import { toLevelPickSelection } from "@/core/level/lib/pick/level-pick-selection";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { ELevelSelectionMode, LevelViewportService } from "@/core/level/services/level-viewport";
import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportClick } from "@/core/render/lib/native/viewport/native-viewport-target";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";

/**
 * Request to pick what the viewport draws at a point.
 */
export interface ILevelPickRequest {
  /** Point in CSS pixels from the viewport's top left corner. */
  point: IRenderViewPoint;
  /** Whether the pick passes through glass. */
  isThrough: boolean;
  /** Effect on the selection, `REPLACE` by default. */
  mode?: ELevelSelectionMode;
}

/**
 * Service for clicks and hovers in the level viewport, which set the selection, the hovered object or the lens focus.
 *
 * Picks survive a new read of the level's parts. Requests in progress are cancelled when their scene is dropped
 * (`LevelResidencyService.onLeave`).
 */
@Injectable()
export class LevelPicksService implements INativeViewportBehavior {
  /** Hover picks, limited to one request at a time. */
  private readonly hovering: LevelHoverPick = new LevelHoverPick();

  private viewport: Nullable<NativeViewport> = null;

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly viewService: LevelViewService = inject(LevelViewService),
    private readonly viewportService: LevelViewportService = inject(LevelViewportService),
    private readonly residencyService: LevelResidencyService = inject(LevelResidencyService)
  ) {}

  /**
   * Picks what is drawn at a point and applies it to the selection.
   *
   * It is cancelled when the shown scene is dropped, since the hit would name something else.
   *
   * @param request - Point, glass handling and selection mode.
   */
  @LatestFlow()
  public *pick(request: ILevelPickRequest): TFlow {
    const viewport: Nullable<NativeViewport> = this.viewport;
    const { point, isThrough, mode = ELevelSelectionMode.REPLACE } = request;

    if (!viewport || !this.residencyService.sessionId) {
      return;
    }

    const hit: Nullable<RenderLevelHit> = yield* call(viewport.pick({ x: point.x, y: point.y, isThrough }));

    this.viewportService.notePicked(hit ? toLevelPick(hit, this.loadService.objects) : null, mode);
  }

  /**
   * Sets the hovered object from a point, with one request at a time ({@link LevelHoverPick}).
   *
   * @param point - Point in CSS pixels from the viewport's top left corner, or null for none.
   */
  @LatestFlow()
  public *hover(point: Nullable<IRenderViewPoint>): TFlow {
    if (!point || !this.viewport || !this.residencyService.sessionId) {
      this.viewportService.noteHovered(null);

      return;
    }

    // The viewport or the level may be gone after the wait.
    const hit: Nullable<RenderLevelHit> = yield* this.hovering.pick(point, () =>
      this.residencyService.sessionId ? this.viewport : null
    );
    const pick: Nullable<TLevelPick> = hit ? toLevelPick(hit, this.loadService.objects) : null;

    this.viewportService.noteHovered(pick?.kind === ELevelPick.OBJECT ? pick.object : null);
  }

  /**
   * Focuses the lens on what is drawn at a point, enables depth of field and ends focus picking.
   *
   * A click that hits nothing keeps the current focus.
   *
   * @param request - Point and glass handling.
   */
  @LatestFlow()
  public *focusAt(request: Omit<ILevelPickRequest, "mode">): TFlow {
    const viewport: Nullable<NativeViewport> = this.viewport;
    const { point, isThrough } = request;
    const { viewService, viewportService } = this;

    viewportService.setFocusPicking(false);

    if (!viewport || !this.residencyService.sessionId) {
      return;
    }

    const hit: Nullable<RenderLevelHit> = yield* call(viewport.pick({ x: point.x, y: point.y, isThrough }));
    const depth: Nullable<number> = hit?.depth ?? null;

    if (depth !== null && depth > 0) {
      viewService.setFeatures({
        ...viewService.features,
        camera: { ...viewService.features.camera, focusDistance: toLevelFocusDistance(depth), isDefocused: true },
      });
    }
  }

  /**
   * Returns the bounding sphere of a spawned object's model.
   *
   * @param object - Spawn index of the object.
   * @returns Centre and radius in renderer space, or null until the model is drawn or without a viewport.
   */
  public async locateSpawnObject(object: number): Promise<Nullable<[number, number, number, number]>> {
    return this.viewport ? this.viewport.locateSpawnObject(object) : null;
  }

  /**
   * Handles a click: focuses the lens while focus picking is on, and picks otherwise.
   *
   * @param click - Point and held modifier keys.
   */
  public click(click: INativeViewportClick): void {
    const { point, isThrough, isToggling } = click;

    if (this.viewportService.isFocusPicking) {
      void this.focusAt({ isThrough, point });
    } else {
      void this.pick({
        isThrough,
        mode: isToggling ? ELevelSelectionMode.TOGGLE : ELevelSelectionMode.REPLACE,
        point,
      });
    }
  }

  /**
   * Hovers the point under the pointer while helpers are shown.
   *
   * @param point - Point in CSS pixels from the viewport's top left corner, or null after the pointer leaves.
   */
  public rest(point: Nullable<IRenderViewPoint>): void {
    void this.hover(this.viewService.helpers.isShown ? point : null);
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    const { loadService, viewService, viewportService } = this;

    this.viewport = viewport;

    return [
      reaction(
        (): ILevelPickParts => ({ objects: loadService.objects, surfaces: loadService.surfaces.value }),
        this.relocate,
        { equals: comparer.shallow }
      ),
      reaction(
        () => viewportService.picked,
        (picked: Nullable<TLevelPick>) => viewport.setSelection(toLevelPickSelection(picked)),
        { fireImmediately: true }
      ),
      // Clears the hover with the helpers, so nothing is highlighted when they return.
      reaction(
        () => viewService.helpers.isShown,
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
   * Cancels the picks of the dropped scene and clears the hovered object.
   */
  @BoundAction()
  private leave(): void {
    cancelFlow(this, "pick");
    cancelFlow(this, "focusAt");
    cancelFlow(this, "hover");
    this.hovering.reset();
    this.viewportService.noteHovered(null);
  }

  /**
   * Finds the picked, selected and hidden objects again in the level's new parts, and drops the missing ones.
   *
   * @param after - New parts.
   * @param before - Parts the picks refer to.
   */
  @BoundAction()
  private relocate(after: ILevelPickParts, before: ILevelPickParts): void {
    const { viewportService } = this;
    const { hidden, picked, selected } = viewportService;
    const relocated: Nullable<TLevelPick> = picked ? relocateLevelPick(picked, before, after) : null;

    if (after.objects === before.objects) {
      if (relocated !== picked) {
        viewportService.notePickRelocated(relocated);
      }

      return;
    }

    viewportService.notePickRelocated(
      relocated,
      relocateLevelObjects(selected, before.objects, after.objects),
      relocateLevelObjects(hidden, before.objects, after.objects)
    );
  }
}
