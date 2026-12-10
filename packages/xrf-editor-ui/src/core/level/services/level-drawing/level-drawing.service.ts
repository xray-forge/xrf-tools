import { inject, Injectable } from "@wirestate/core";
import { comparer, Computed, reaction } from "@wirestate/mobx";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import {
  ERenderDlssAvailability,
  RenderAntialiasing,
  RenderDlssAvailability,
  RenderFrameReport,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldToggles } from "@xrf/ipc/types/xrf-world";
import { Maybe, Nullable } from "@xrf/types";

import { ILevelBox, toLevelBox } from "@/core/level/lib/extent/level-extent";
import {
  LEVEL_FEATURE_TOGGLES_ON,
  TLevelOutputOptions,
  toLevelOutput,
  toLevelRendererAntialiasing,
  toLevelRendererFeatures,
} from "@/core/level/lib/features/level-feature-options";
import {
  toLevelHelperRenderOptions,
  toLevelListingPlaceMap,
  toLevelSpawnIndices,
} from "@/core/level/lib/objects/level-helper-render";
import { DEFAULT_LEVEL_RENDER_CONFIG, ILevelRenderConfig } from "@/core/level/lib/render/level-render-config";
import { toLevelFrameOverlays } from "@/core/level/lib/render/level-render-frame";
import { toLevelViewOptions } from "@/core/level/lib/render/level-render-view";
import { ELevelShading, toShownLevelShading } from "@/core/level/lib/view/level-shading";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { toDrawnAntialiasing } from "@/core/render/lib/features/image/render-antialiasing-choices";
import { toNativeWorldToggles } from "@/core/render/lib/native/contract/native-view-options";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { toRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { INativeViewportBehavior, NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { RenderSettingsService } from "@/core/render/services/render-settings";

/**
 * What the open level is drawn with on the GPU drawing it: the toolbar, the console profile and the settings together,
 * what the world lets play, and the overlays over it.
 */
@Injectable()
export class LevelDrawingService implements INativeViewportBehavior {
  /** The overlays' sizes. */
  private readonly config: ILevelRenderConfig = DEFAULT_LEVEL_RENDER_CONFIG;

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly consoleProfileService: LevelConsoleProfileService = inject(LevelConsoleProfileService),
    private readonly viewService: LevelViewService = inject(LevelViewService),
    private readonly viewportService: LevelViewportService = inject(LevelViewportService),
    private readonly weatherService: LevelWeatherService = inject(LevelWeatherService),
    private readonly nativeViewportService: NativeViewportService = inject(NativeViewportService),
    private readonly deviceService: RenderDeviceService = inject(RenderDeviceService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /** Whether the GPU drawing the view traces rays, taken as yes until the renderer names its GPU. */
  @Computed()
  public get isTraceable(): boolean {
    return this.deviceService.device?.hasRayQueries ?? true;
  }

  /** Whether the view's frame is drawn smaller than the viewport. */
  @Computed()
  public get isUpscaled(): boolean {
    const frame: RenderFrameReport = this.nativeViewportService.frame;

    return frame.renderWidth > 0 && frame.renderWidth < frame.width;
  }

  /**
   * Whether the GPU drawing the view upscales with DLSS, and what it lacks where not: available until the renderer
   * names its GPU.
   */
  @Computed()
  public get dlss(): RenderDlssAvailability {
    return this.deviceService.device?.dlss ?? ERenderDlssAvailability.AVAILABLE;
  }

  /** Whether the GPU drawing the view reconstructs rays with DLSS: available until the renderer names its GPU. */
  @Computed()
  public get rayReconstruction(): RenderDlssAvailability {
    return this.deviceService.device?.rayReconstruction ?? ERenderDlssAvailability.AVAILABLE;
  }

  /** Whether the view's last frame was reconstructed by DLSS ray reconstruction, its traces taken raw. */
  @Computed()
  public get isRayReconstructed(): boolean {
    return this.nativeViewportService.frame.isRayReconstructed;
  }

  /** What smooths the view's frame: the toolbar's antialiasing over the settings', FSR for DLSS on a GPU without it. */
  @Computed()
  public get antialiasing(): RenderAntialiasing {
    const { renderSettingsService, viewService } = this;

    return toDrawnAntialiasing(
      toLevelRendererAntialiasing(
        renderSettingsService.rendererFeatures.antialiasing,
        viewService.features,
        viewService.options.isAntialiased
      ),
      this.dlss
    );
  }

  /** What the viewport shows of its surfaces: the view's shading, the final frame for FSR's while FSR is not drawing. */
  @Computed()
  public get shading(): ELevelShading {
    return toShownLevelShading(this.viewService.shading, this.antialiasing);
  }

  /** Every feature as the view draws it with every toolbar toggle on, which its popovers show and its snapshots keep. */
  @Computed()
  public get features(): IRenderFeatureSettings {
    return toLevelRendererFeatures(
      this.renderSettingsService.rendererFeatures,
      this.viewService.features,
      LEVEL_FEATURE_TOGGLES_ON
    );
  }

  /** What the level is asked to be drawn with: the toolbar, the console profile and the settings together. */
  @Computed()
  public get options(): RenderViewOptions {
    const { consoleProfileService, renderSettingsService, viewService, viewportService, weatherService } = this;
    const output: Required<TLevelOutputOptions> = toLevelOutput(
      viewService.features.output,
      renderSettingsService.renderResolution,
      renderSettingsService.renderOutputScale
    );

    const options: RenderViewOptions = toLevelViewOptions({
      features: renderSettingsService.rendererFeatures,
      hemiStrength: viewService.hemiStrength,
      lod: viewService.lod,
      consoleProfile: consoleProfileService.consoleProfile,
      options: viewService.options,
      output: toRenderOutput(output.resolution, output.scale),
      shading: this.shading,
      sunShafts: weatherService.sunShafts,
      view: viewService.features,
    });
    const { hidden, hovered, selected } = viewportService;

    return {
      ...options,
      helpers: toLevelHelperRenderOptions(viewService.helpers, { hidden, hovered, selected }, this.listingPlaces),
    };
  }

  /** Each listed level object's place in the listing by its key, which names its helper: built once a listing. */
  @Computed()
  public get listingPlaces(): ReadonlyMap<string, number> {
    return toLevelListingPlaceMap(this.loadService.objects?.objects ?? []);
  }

  /** What of the level's world the toolbar lets play, less the spawned objects hidden one by one, and what is heard. */
  @Computed()
  public get worldToggles(): WorldToggles {
    const options: ILevelViewOptions = this.viewService.options;

    return toNativeWorldToggles(options, toLevelSpawnIndices(this.viewportService.hidden), {
      isAmbience: options.isAmbienceHeard,
      isHeard: options.isSoundHeard,
      isMusic: options.isMusicHeard,
      isWorld: options.isWorldHeard,
    });
  }

  /** Tells the viewport what the level is drawn with, what its world plays and the overlays over it, as each changes. */
  public attach(viewport: NativeViewport): Array<() => void> {
    const { loadService, viewService, config } = this;

    return [
      reaction(
        () => this.options,
        (options: RenderViewOptions) => viewport.setViewOptions(options),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        () => this.worldToggles,
        (toggles: WorldToggles) => viewport.setWorldToggles(toggles),
        { equals: comparer.structural, fireImmediately: true }
      ),
      // Keyed by the extent and the switches alone: the overlays themselves are long arrays.
      reaction(
        () => {
          const level: Maybe<SelectedLevelDescription> = loadService.level.value?.selected.value;
          const { isAxesVisible, isGridVisible, isSunMarked } = viewService.options;
          const box: Nullable<ILevelBox> = level ? toLevelBox(level.bounds) : null;

          return { box, isAxesVisible, isGridVisible, isSunMarked };
        },
        ({ box, ...options }) => viewport.setOverlays(toLevelFrameOverlays(box, options, config)),
        { equals: comparer.structural, fireImmediately: true }
      ),
    ];
  }
}
