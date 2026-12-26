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

/**
 * Overlay toggles with every overlay hidden.
 */
const NO_VISUAL_OVERLAYS = { isAxesVisible: false, isGridVisible: false, isSkeletonVisible: false } as const;

/**
 * Scene the renderer draws a model as, with the model's session.
 */
interface IShownScene {
  scene: number;
  sessionId: Nullable<string>;
}

/**
 * Shows the open model in the tool's native viewport, applies its pose and view options, and frames the camera on it.
 */
@Injectable()
export class VisualRenderService implements INativeViewportBehavior {
  /** Whether the reveal waits until the model is drawn; before that the viewport shows only its grid. */
  public readonly isRevealDeferred: boolean = true;

  private readonly config: IVisualPreviewSceneConfig = DEFAULT_VISUAL_PREVIEW_SCENE_CONFIG;

  /** Attached viewport, or null. */
  private viewport: Nullable<NativeViewport> = null;
  /** Host of the attached viewport, whose load reports tell when the model is fully drawn. */
  private host: Nullable<INativeViewportHost> = null;
  /** Whether the camera was fitted to a model since the viewport attached. */
  private hasFramed: boolean = false;
  /** Whether the textures of the shown model were described. */
  private hasDescribed: boolean = false;
  /** Scene and session of the shown model, or null until the renderer answers. */
  @RefObservable()
  private shown: Nullable<IShownScene> = null;

  public constructor(
    private readonly source: IVisualRenderSource = inject(VISUAL_RENDER_SOURCE),
    private readonly loadService: VisualLoadService = inject(VisualLoadService),
    private readonly viewService: VisualViewService = inject(VisualViewService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /**
   * Scene of the shown model, which load reports name, or null until the renderer answers.
   */
  private get scene(): Nullable<number> {
    return this.shown?.scene ?? null;
  }

  /**
   * Scene of the source's current model, or null until the renderer answers for its session.
   *
   * Overlays sized to the next model are therefore never sent for the previous one.
   */
  private get modelScene(): Nullable<number> {
    const shown: Nullable<IShownScene> = this.shown;

    return shown && shown.sessionId === this.source.sessionId ? shown.scene : null;
  }

  /**
   * Whether the viewport draws the open model with everything loaded.
   */
  @Computed()
  public get isDrawn(): boolean {
    const scene: Nullable<number> = this.modelScene;
    const report: Nullable<RenderLoadReport> = scene === null ? null : (this.host?.load ?? null);

    return report !== null && report.isReady && report.scene === scene;
  }

  /**
   * Moves the camera towards the model or away from it.
   *
   * @param step - Factor that multiplies the camera distance.
   */
  public dolly(step: number): void {
    this.viewport?.commandCamera({ kind: EWorldCameraCommand.DOLLY, step });
  }

  /**
   * Fits the camera to the open model again.
   */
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
      // Tracks only the inputs, because the overlays are long arrays. They are sent once the renderer returns the
      // model's scene, so a grid sized to the next model waits for it.
      reaction(
        () => {
          // A picture of the model has no overlays.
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

  /**
   * Detaches the viewport and resets its state, so the next attach frames its first model again.
   */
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
   * Reveals the viewport once the shown model is fully drawn.
   *
   * It runs on both the show answer and the load report, as either can come last. Without a model the viewport stays
   * hidden under the empty state.
   */
  private revealWhenDrawn(): void {
    const report: Nullable<RenderLoadReport> = this.host?.load ?? null;

    if (this.scene !== null && report?.isReady && report.scene === this.scene) {
      this.host?.reveal();
    }
  }

  /**
   * Requests the texture reports once per shown model, after everything is loaded.
   *
   * A late load report of the previous model is ignored.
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
   * Fits the camera to the first model shown since the viewport attached. Later models keep the user's camera.
   */
  @BoundAction()
  private frameOnce(): void {
    if (this.hasFramed || !this.source.model || !this.viewport) {
      return;
    }

    this.hasFramed = true;
    this.fitCamera();
  }

  /**
   * Fits the camera to the open model.
   *
   * Setting an unchanged start keeps the user's rotation, so a reset follows it.
   */
  private fitCamera(): void {
    const model: Nullable<IVisualModelViews> = this.source.model;

    if (model && this.viewport) {
      this.viewport.setCamera(toVisualCamera(model.fit, this.config));
      this.viewport.commandCamera({ kind: EWorldCameraCommand.RESET });
    }
  }
}
