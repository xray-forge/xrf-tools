import { inject, Injectable } from "@wirestate/core";
import { comparer, reaction, RefObservable, runInAction } from "@wirestate/mobx";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import {
  ERenderTextureState,
  RenderLoadReport,
  RenderTextureReport,
  RenderViewOptions,
  RenderViewportId,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCameraCommand } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { toRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import {
  TEXTURE_SURFACE_CAMERA,
  toTexturesShowRequest,
  toTextureViewOptions,
  TTexturesShowRequest,
} from "@/core/textures/lib/render/texture-surface-render";
import { dragTextureLighting } from "@/core/textures/lib/texture-lighting";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureViewService } from "@/core/textures/services/texture-view";
import { watchDevicePixelRatio } from "@/lib/dom/device-pixel-ratio";

/**
 * Shows the selected texture on a body in the tool's native viewport, and moves its camera and light.
 */
@Injectable()
export class TextureRenderService implements INativeViewportBehavior {
  /**
   * Reason the shown texture cannot be laid on the body; null while it is being read or is drawn.
   */
  @RefObservable()
  public baseFailure: Nullable<string> = null;

  /** Attached viewport, or null when none is. */
  private viewport: Nullable<NativeViewport> = null;
  /** Host of the viewport, which gives the element size for light drags and the load reports. */
  private host: Nullable<INativeViewportHost> = null;
  /** Whether the files of the shown texture were already checked. */
  private hasDescribed: boolean = false;
  /** Scene of the shown texture, as its load reports name it; null until the renderer answers. */
  private scene: Nullable<number> = null;
  /** Device pixels per CSS pixel, which size the checkerboard's squares. */
  @RefObservable()
  private pixelRatio: number = window.devicePixelRatio;

  public constructor(
    private readonly selectionService: TextureSelectionService = inject(TextureSelectionService),
    private readonly viewService: TextureViewService = inject(TextureViewService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /**
   * Swings the light by a drag over the body and stores the result.
   *
   * @param deltaX - Horizontal movement since the last move, in pixels.
   * @param deltaY - Vertical movement since the last move, in pixels.
   */
  public dragLight(deltaX: number, deltaY: number): void {
    const container: Nullable<HTMLElement> = this.host?.container ?? null;

    this.viewService.setLighting(
      dragTextureLighting(
        this.viewService.lighting,
        deltaX,
        deltaY,
        container?.clientWidth ?? 1,
        container?.clientHeight ?? 1
      )
    );
  }

  /**
   * Moves the camera towards the body or away from it.
   *
   * @param step - Factor applied to the distance.
   */
  public dolly(step: number): void {
    this.viewport?.commandCamera({ kind: EWorldCameraCommand.DOLLY, step });
  }

  /**
   * Returns the camera to its first distance and angle.
   */
  public reset(): void {
    this.viewport?.commandCamera({ kind: EWorldCameraCommand.RESET });
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;
    this.host = host;

    viewport.setCamera(TEXTURE_SURFACE_CAMERA);

    return [
      watchDevicePixelRatio((ratio: number) => {
        runInAction(() => {
          this.pixelRatio = ratio;
        });
      }),
      reaction(
        (): TTexturesShowRequest =>
          toTexturesShowRequest(this.selectionService.selected.value ?? null, this.viewService.options),
        (request: TTexturesShowRequest) => this.showTexture(request),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        (): RenderViewOptions =>
          toTextureViewOptions(
            this.viewService.options,
            this.viewService.lighting,
            this.renderSettingsService.rendererFeatures,
            this.pixelRatio,
            toRenderOutput(this.renderSettingsService.renderResolution, this.renderSettingsService.renderOutputScale)
          ),
        (options: RenderViewOptions) => viewport.setViewOptions(options),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        () => host.load,
        () => this.describeWhenReady()
      ),
      () => this.release(),
    ];
  }

  /**
   * Checks whether the shown texture could be read, once the renderer reports its scene ready.
   *
   * A texture still loading is never reported as unreadable, and a report of the previous scene is ignored.
   */
  private describeWhenReady(): void {
    const reference: Nullable<string> = this.selectionService.selected.value?.reference ?? null;
    const report: Nullable<RenderLoadReport> = this.host?.load ?? null;

    if (report?.isReady && report.scene === this.scene && reference && !this.hasDescribed && this.viewport) {
      this.hasDescribed = true;
      void this.viewport.describeTextureLoads().then((reports: Array<RenderTextureReport>) => {
        const base: Nullable<RenderTextureReport> = reports.find((it) => it.reference === reference) ?? null;

        runInAction(() => {
          this.baseFailure =
            base?.state.kind === ERenderTextureState.FAILED
              ? base.state.reason
              : base?.state.kind === ERenderTextureState.MISSING
                ? "The texture resolves to no file"
                : null;
        });
      });
    }
  }

  /**
   * Forgets the detached viewport and the texture shown in it.
   */
  private release(): void {
    this.viewport = null;
    this.host = null;
    this.hasDescribed = false;
    this.scene = null;

    runInAction(() => {
      this.baseFailure = null;
    });
  }

  private showTexture(request: TTexturesShowRequest): void {
    this.hasDescribed = false;
    this.scene = null;

    runInAction(() => {
      this.baseFailure = null;
    });

    this.host?.show(
      (viewport: NativeViewport) =>
        viewport.ask("showTexture", (id: RenderViewportId) => texturesCommands.showTexture(id, request), null),
      (scene: Nullable<number>) => {
        this.scene = scene;
        this.describeWhenReady();
      }
    );
  }
}
