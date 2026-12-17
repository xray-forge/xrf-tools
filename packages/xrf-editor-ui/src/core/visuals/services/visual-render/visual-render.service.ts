import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, Computed, reaction, RefObservable, runInAction } from "@wirestate/mobx";
import { EMPTY_SET } from "@xrf/collections";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import {
  RenderLoadReport,
  RenderTextureReport,
  RenderViewOptions,
  RenderViewportId,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCameraCommand, WorldModelPose } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { toRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { BIND_POSE, IVisualRenderSource, VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import {
  toVisualCamera,
  toVisualObjectViewOptions,
  toVisualOverlays,
  toVisualViewOptions,
} from "@/core/visuals/lib/render/visual-render";
import { DEFAULT_VISUAL_PREVIEW_SCENE_CONFIG, IVisualPreviewSceneConfig } from "@/core/visuals/lib/scene/scene-config";
import { IVisualModelViews } from "@/core/visuals/lib/visual-views";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualViewService } from "@/core/visuals/services/visual-view";

/** None of the helpers drawn over a model. */
const NO_VISUAL_OVERLAYS = { isAxesVisible: false, isGridVisible: false, isSkeletonVisible: false } as const;

/** A scene the renderer drew a model as, and the session the model was shown from. */
interface IShownScene {
  scene: number;
  sessionId: Nullable<string>;
}

/**
 * Shows the open model in the tool's native viewport, posed and lit as its view asks, and frames the camera on it.
 */
@Injectable()
export class VisualRenderService implements INativeViewportBehavior {
  /** The viewport attaches before its model opens: revealed then, it would show the grid it draws meanwhile. */
  public readonly isRevealDeferred: boolean = true;

  private readonly config: IVisualPreviewSceneConfig = DEFAULT_VISUAL_PREVIEW_SCENE_CONFIG;

  /** The viewport the model is shown in, while one is attached. */
  private viewport: Nullable<NativeViewport> = null;
  /** What hosts it, whose load reports say when the model is drawn whole. */
  private host: Nullable<INativeViewportHost> = null;
  /** Whether the attached viewport has fitted its camera to a model yet. */
  private hasFramed: boolean = false;
  /** Whether the shown model's textures were described since it was shown. */
  private hasDescribed: boolean = false;
  /** The scene the shown model is drawn as and the session it was shown from; null until the renderer answers. */
  @RefObservable()
  private shown: Nullable<IShownScene> = null;

  public constructor(
    private readonly source: IVisualRenderSource = inject(VISUAL_RENDER_SOURCE),
    private readonly loadService: VisualLoadService = inject(VisualLoadService),
    private readonly viewService: VisualViewService = inject(VisualViewService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /** The scene the shown model is drawn as, which its load reports name; null until the renderer answers. */
  private get scene(): Nullable<number> {
    return this.shown?.scene ?? null;
  }

  /**
   * The scene the source's model is drawn as, or null until the renderer answers for its session, so helpers sized to
   * the next model are never sent for the one it replaces.
   */
  private get modelScene(): Nullable<number> {
    const shown: Nullable<IShownScene> = this.shown;

    return shown && shown.sessionId === this.source.sessionId ? shown.scene : null;
  }

  /** Whether the viewport draws the open model whole, everything it opens with resident. */
  @Computed()
  public get isDrawn(): boolean {
    const scene: Nullable<number> = this.modelScene;
    const report: Nullable<RenderLoadReport> = scene === null ? null : (this.host?.load ?? null);

    return report !== null && report.isReady && report.scene === scene;
  }

  /**
   * Moves the camera towards the model or away from it.
   *
   * @param step - What to multiply the distance by.
   */
  public dolly(step: number): void {
    this.viewport?.commandCamera({ kind: EWorldCameraCommand.DOLLY, step });
  }

  /** Frames the open model again. */
  public resetCamera(): void {
    this.fitCamera();
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;
    this.host = host;

    return [
      reaction(
        () => ({ detail: this.viewService.detail, sessionId: this.source.sessionId }),
        ({ detail, sessionId }) => this.showModel(sessionId, detail),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(() => this.source.model, this.frameOnce, { fireImmediately: true }),
      reaction(
        (): RenderViewOptions => {
          const { lighting, object, objectBackdrop, options } = this.viewService;
          const view: RenderViewOptions = toVisualViewOptions(
            options,
            lighting,
            this.config,
            this.renderSettingsService.rendererFeatures,
            toRenderOutput(this.renderSettingsService.renderResolution, this.renderSettingsService.renderOutputScale)
          );

          return object ? toVisualObjectViewOptions(object, objectBackdrop, view, window.devicePixelRatio) : view;
        },
        (options: RenderViewOptions) => viewport.setViewOptions(options),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        (): WorldModelPose => {
          const { frame, motion } = this.source.pose ?? BIND_POSE;

          return { frame, hiddenBones: [...(this.source.hiddenBoneIndices ?? EMPTY_SET)], motion };
        },
        (pose: WorldModelPose) => viewport.poseModel(pose),
        { equals: comparer.structural, fireImmediately: true }
      ),
      // Keyed by the switches, the extent and the joint alone: the overlays themselves are long arrays. Sent for the
      // model's scene once the renderer names it, so a grid sized to the next model waits for it to be drawn.
      reaction(
        () => {
          // A picture of the model shows nothing but the model.
          const { isAxesVisible, isGridVisible, isSkeletonVisible } = this.viewService.object
            ? NO_VISUAL_OVERLAYS
            : this.viewService.options;

          return {
            joint: this.source.highlightedJoint ?? null,
            options: { isAxesVisible, isGridVisible, isSkeletonVisible },
            radius: this.source.model?.fit.radius ?? 1,
            scene: this.modelScene,
          };
        },
        ({ joint, options, radius, scene }) => {
          if (scene !== null) {
            viewport.setOverlays(toVisualOverlays(options, radius, joint, this.config), scene);
          }
        },
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        () => host.load,
        () => {
          this.revealWhenDrawn();
          this.describeWhenReady();
        }
      ),
      () => this.release(),
    ];
  }

  /** A view mounted again frames what it opens with, as a view first shown does. */
  private release(): void {
    this.viewport = null;
    this.host = null;
    this.hasFramed = false;
    this.hasDescribed = false;

    runInAction(() => {
      this.shown = null;
    });
  }

  private showModel(sessionId: Nullable<string>, detail: number): void {
    this.hasDescribed = false;

    runInAction(() => {
      this.shown = null;
    });

    this.host?.show(
      (viewport: NativeViewport) =>
        viewport.ask("showModel", (id: RenderViewportId) => visualsCommands.showModel(id, sessionId, detail), null),
      (scene: Nullable<number>) => {
        runInAction(() => {
          this.shown = scene === null ? null : { scene, sessionId };
        });

        this.revealWhenDrawn();
        this.describeWhenReady();
      }
    );
  }

  /**
   * Reveals the viewport once it draws the shown model whole, whichever of the show's answer and the load report comes
   * last. With no model shown it stays under the page's empty state.
   */
  private revealWhenDrawn(): void {
    const report: Nullable<RenderLoadReport> = this.host?.load ?? null;

    if (this.scene !== null && report?.isReady && report.scene === this.scene) {
      this.host?.reveal();
    }
  }

  /**
   * Describes the shown model's textures once everything it opens with is resident, so the panels never report a
   * texture still on its way; a ready report of the model shown before it describes nothing.
   */
  private describeWhenReady(): void {
    const sessionId: Nullable<string> = this.source.sessionId;
    const report: Nullable<RenderLoadReport> = this.host?.load ?? null;

    if (!report?.isReady || report.scene !== this.scene || !sessionId || this.hasDescribed || !this.viewport) {
      return;
    }

    this.hasDescribed = true;
    void this.viewport
      .describeTextureLoads()
      .then((reports: Array<RenderTextureReport>) => this.loadService.noteTextures(sessionId, reports));
  }

  /**
   * Fits the camera to the first model a view shows, and only that one: clicking through a tree keeps the view the
   * person has, rather than jumping with every model. The camera control's reset fits the open model again.
   */
  @BoundAction()
  private frameOnce(): void {
    if (this.hasFramed || !this.source.model || !this.viewport) {
      return;
    }

    this.hasFramed = true;
    this.fitCamera();
  }

  /** Fits the camera to the open model: described, then reset, since the same start again keeps the camera turned. */
  private fitCamera(): void {
    const model: Nullable<IVisualModelViews> = this.source.model;

    if (model && this.viewport) {
      this.viewport.setCamera(toVisualCamera(model.fit, this.config));
      this.viewport.commandCamera({ kind: EWorldCameraCommand.RESET });
    }
  }
}
