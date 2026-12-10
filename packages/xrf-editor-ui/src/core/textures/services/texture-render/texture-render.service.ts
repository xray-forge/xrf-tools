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
 * Shows the selected texture in the tool's native viewport, on the body its view asks for, and moves the camera and
 * the light over it.
 */
@Injectable()
export class TextureRenderService implements INativeViewportBehavior {
  /**
   * Why the texture shown cannot be laid on the body, once the renderer has read it; null while it is drawn or read.
   */
  @RefObservable()
  public baseFailure: Nullable<string> = null;

  /** The viewport the texture is shown in, while one is attached. */
  private viewport: Nullable<NativeViewport> = null;
  /** What hosts it, whose element a light drag is measured against and whose load reports say what was read. */
  private host: Nullable<INativeViewportHost> = null;
  /** Whether the shown texture's files were described since it was shown. */
  private hasDescribed: boolean = false;
  /** The scene the shown texture is drawn as, which its load reports name; null until the renderer answers. */
  private scene: Nullable<number> = null;
  /** The display's scale, which the backdrop's squares are sized by. */
  @RefObservable()
  private pixelRatio: number = window.devicePixelRatio;

  public constructor(
    private readonly selectionService: TextureSelectionService = inject(TextureSelectionService),
    private readonly viewService: TextureViewService = inject(TextureViewService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /**
   * Swings the light by a drag over the body, and keeps what it swung to.
   *
   * @param deltaX - Pixels dragged since the last move, across.
   * @param deltaY - The same, down.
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
   * @param step - What to multiply the distance by.
   */
  public dolly(step: number): void {
    this.viewport?.commandCamera({ kind: EWorldCameraCommand.DOLLY, step });
  }

  /** Back to the distance and the angle the body is first seen from. */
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
   * Asks what became of the shown texture once everything it opens with is resident, so a texture still on its way is
   * never reported unreadable; a ready report of the texture shown before it asks nothing.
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

  /** Forgets the viewport, which went, and what was shown in it. */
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
