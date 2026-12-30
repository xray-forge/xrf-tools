import { Injectable, OnDeprovision, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction, RefObservable, runInAction } from "@wirestate/mobx";
import { renderCommands } from "@xrf/ipc/commands/render";
import {
  ERenderLowLatency,
  ERenderThreadAffinity,
  RENDER_DEFAULT_SETTINGS,
  RENDER_DEFAULT_TIME_SLICE_BUDGET,
  RenderBackendAvailability,
  RenderGraphSettings,
  RenderSettings,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Logger } from "@xrf/logging";
import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";

import {
  IRenderFeatureChoice,
  listUnkeptRenderSettings,
  mergeRenderFeatureOverrides,
  resolveRenderFeatures,
  toRenderFeatureChoice,
} from "@/core/render/lib/settings/choice/render-feature-choice";
import { IRenderFeatureOverrides } from "@/core/render/lib/settings/choice/render-feature-overrides";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset } from "@/core/render/lib/settings/choice/render-preset";
import {
  toRenderBackend,
  toRenderBackendChoice,
  TRenderBackendChoice,
} from "@/core/render/lib/settings/device/render-backend-choice";
import {
  TFrameRateLimit,
  toFrameRateLimit,
  toRenderFrameRate,
} from "@/core/render/lib/settings/device/render-frame-rate-limit";
import { toRenderGpuChoice } from "@/core/render/lib/settings/device/render-gpu-choice";
import { DEFAULT_RENDER_GRAPH_SETTINGS } from "@/core/render/lib/settings/device/render-graph-settings";
import {
  ERenderResolution,
  RENDER_OUTPUT_SCALES,
  toRenderOutputScale,
  toRenderResolution,
} from "@/core/render/lib/settings/device/render-resolution";
import {
  booleanCodec,
  FRAME_RATE_LIMIT_STORAGE_KEY,
  GPU_TIMED_STORAGE_KEY,
  jsonCodec,
  RENDER_BACKEND_STORAGE_KEY,
  RENDER_GPU_STORAGE_KEY,
  RENDER_OUTPUT_SCALE_STORAGE_KEY,
  RENDER_RESOLUTION_STORAGE_KEY,
  RENDERER_FEATURES_STORAGE_KEY,
  StoredValue,
  textCodec,
  VSYNC_STORAGE_KEY,
} from "@/core/storage";

/**
 * Renderer settings every viewport shares: frame rate, graphics API, GPU, resolution and features.
 */
@Injectable()
export class RenderSettingsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly storedFrameRateLimit: StoredValue<TFrameRateLimit> = new StoredValue(
    FRAME_RATE_LIMIT_STORAGE_KEY,
    textCodec(toFrameRateLimit)
  );

  private readonly storedGpuTimed: StoredValue<boolean> = new StoredValue(GPU_TIMED_STORAGE_KEY, booleanCodec(false));

  private readonly storedVsync: StoredValue<boolean> = new StoredValue(VSYNC_STORAGE_KEY, booleanCodec(true));

  private readonly storedRenderBackend: StoredValue<TRenderBackendChoice> = new StoredValue(
    RENDER_BACKEND_STORAGE_KEY,
    textCodec(toRenderBackendChoice)
  );

  private readonly storedRenderGpu: StoredValue<Nullable<RenderGpu>> = new StoredValue(
    RENDER_GPU_STORAGE_KEY,
    jsonCodec(toRenderGpuChoice)
  );

  private readonly storedRenderResolution: StoredValue<ERenderResolution> = new StoredValue(
    RENDER_RESOLUTION_STORAGE_KEY,
    textCodec(toRenderResolution)
  );

  private readonly storedRenderOutputScale: StoredValue<number> = new StoredValue(
    RENDER_OUTPUT_SCALE_STORAGE_KEY,
    textCodec(toRenderOutputScale)
  );

  private readonly storedRendererChoice: StoredValue<IRenderFeatureChoice> = new StoredValue(
    RENDERER_FEATURES_STORAGE_KEY,
    jsonCodec(RenderSettingsService.readRendererChoice)
  );

  /**
   * Frame graph mechanisms in use.
   *
   * All are on unless one is turned off to bisect a difference in a capture. The choice lasts for the session.
   */
  @Observable()
  public graph: RenderGraphSettings = { ...DEFAULT_RENDER_GRAPH_SETTINGS };

  /**
   * GPU time each frame gives the renderer's work that is drawn once in several frames, in milliseconds. A change lasts
   * for the session.
   */
  @Observable()
  public timeSliceBudget: number = RENDER_DEFAULT_TIME_SLICE_BUDGET;

  /** Backends as the renderer last probed them, or null before. */
  @RefObservable()
  public renderBackends: Nullable<ReadonlyArray<RenderBackendAvailability>> = null;

  /** Number of holds that time every pass on the GPU, regardless of `isGpuTimed`. */
  @Observable()
  private gpuTimingHolds: number = 0;

  /** Stops sending the settings to the renderer; null while not provisioned. */
  private stopConfiguring: Nullable<() => void> = null;

  /**
   * Frame rate limit of every viewport.
   */
  @Computed()
  public get frameRateLimit(): TFrameRateLimit {
    return this.storedFrameRateLimit.value;
  }

  /**
   * Whether every viewport times its passes on the GPU. No preset sets it, since it costs frame rate.
   */
  @Computed()
  public get isGpuTimed(): boolean {
    return this.storedGpuTimed.value;
  }

  /**
   * Whether frames wait for the display's refresh, on by default.
   */
  @Computed()
  public get isVsync(): boolean {
    return this.storedVsync.value;
  }

  /**
   * Graphics API chosen for every viewport: one by name, or the first that works.
   */
  @Computed()
  public get renderBackend(): TRenderBackendChoice {
    return this.storedRenderBackend.value;
  }

  /**
   * GPU chosen for every viewport, or null for the automatic one.
   */
  @Computed()
  public get renderGpu(): Nullable<RenderGpu> {
    return this.storedRenderGpu.value;
  }

  /**
   * Resolution of every viewport's frame: its own size times the output scale, or a height in its shape.
   */
  @Computed()
  public get renderResolution(): ERenderResolution {
    return this.storedRenderResolution.value;
  }

  /**
   * Scale of the automatic resolution, a share of the viewport's sides.
   */
  @Computed()
  public get renderOutputScale(): number {
    return this.storedRenderOutputScale.value;
  }

  /**
   * Preset of every viewport and the changes on top of it.
   */
  @Computed()
  public get rendererChoice(): IRenderFeatureChoice {
    return this.storedRendererChoice.value;
  }

  /**
   * Every renderer feature as the choice sets it.
   */
  @Computed()
  public get rendererFeatures(): IRenderFeatureSettings {
    return resolveRenderFeatures(this.rendererChoice);
  }

  /**
   * Settings sent to the renderer for every viewport.
   *
   * The renderer falls back to the first graphics API that works when the chosen one does not.
   */
  @Computed()
  public get renderSettings(): RenderSettings {
    return {
      backend: toRenderBackend(this.renderBackend),
      gpu: this.renderGpu === null ? null : { ...this.renderGpu },
      frameRate: toRenderFrameRate(this.frameRateLimit, this.isVsync),
      graph: { ...this.graph },
      isGpuTimed: this.isGpuTimed || this.gpuTimingHolds > 0,
      // The editor's windows are not low latency, so the renderer paces their frames itself regardless of this.
      lowLatency: ERenderLowLatency.OFF,
      threadAffinity: ERenderThreadAffinity.AUTO,
      timeSliceBudget: this.timeSliceBudget,
      // Every viewport samples one texture cache, so its filtering and quality are shared.
      textureFiltering: this.rendererFeatures.textureFiltering,
      textureQuality: this.rendererFeatures.textureQuality,
      isTextureStreaming: RENDER_DEFAULT_SETTINGS.isTextureStreaming,
      // The editor's levels keep released resources in pools sized from the GPU.
      streamingPools: { ...RENDER_DEFAULT_SETTINGS.streamingPools },
    };
  }

  /**
   * Sends the settings to the renderer now and on each change, with or without a viewport attached.
   *
   * Provisioning again replaces the reaction.
   */
  @OnProvision()
  public onProvision(): void {
    this.stopConfiguring?.();
    this.stopConfiguring = reaction(
      () => this.renderSettings,
      (settings: RenderSettings) =>
        void renderCommands
          .configure(settings)
          .catch((error: unknown) => this.log.warn("The renderer refused its settings:", error)),
      { equals: comparer.structural, fireImmediately: true }
    );
  }

  /**
   * Stops sending the settings to the renderer.
   */
  @OnDeprovision()
  public onDeprovision(): void {
    this.stopConfiguring?.();
    this.stopConfiguring = null;
  }

  /**
   * Parses a stored choice and logs the settings the schema does not take.
   *
   * @param stored - Parsed stored choice, or null when none was stored.
   * @returns The choice, or the default when none was stored.
   */
  private static readRendererChoice(stored: unknown): IRenderFeatureChoice {
    const choice: IRenderFeatureChoice = toRenderFeatureChoice(stored);
    const unkept: Array<string> = listUnkeptRenderSettings(
      (stored as Nullable<{ overrides?: unknown }>)?.overrides,
      choice.overrides
    );

    if (unkept.length) {
      Logger.warn("Stored renderer settings the schema does not take, left to the preset:", unkept);
    }

    return choice;
  }

  @BoundAction()
  public setFrameRateLimit(limit: TFrameRateLimit): void {
    this.log.info("Set frame rate limit:", limit);

    this.storedFrameRateLimit.set(limit);
  }

  @BoundAction()
  public setVsync(isVsync: boolean): void {
    this.log.info("Set vsync:", isVsync);

    this.storedVsync.set(isVsync);
  }

  @BoundAction()
  public setGpuTimed(isGpuTimed: boolean): void {
    this.log.info("Set GPU timing:", isGpuTimed);

    this.storedGpuTimed.set(isGpuTimed);
  }

  /**
   * Times every viewport's passes on the GPU until released, without changing the setting.
   *
   * @returns Releases the hold; later calls do nothing.
   */
  @BoundAction()
  public holdGpuTiming(): () => void {
    let isHeld: boolean = true;

    this.gpuTimingHolds += 1;

    return () => {
      if (isHeld) {
        isHeld = false;
        runInAction(() => {
          this.gpuTimingHolds -= 1;
        });
      }
    };
  }

  @BoundAction()
  public setGraph(graph: RenderGraphSettings): void {
    this.log.info("Set frame graph:", graph);

    this.graph = { ...graph };
  }

  @BoundAction()
  public setTimeSliceBudget(timeSliceBudget: number): void {
    this.log.info("Set time-slice budget:", timeSliceBudget);

    this.timeSliceBudget = Math.max(0, timeSliceBudget);
  }

  @BoundAction()
  public setRenderBackend(choice: TRenderBackendChoice): void {
    this.log.info("Set render backend:", choice);

    this.storedRenderBackend.set(choice);
  }

  @BoundAction()
  public setRenderGpu(gpu: Nullable<RenderGpu>): void {
    this.log.info("Set render GPU:", gpu);

    this.storedRenderGpu.set(gpu);
  }

  /**
   * Probes the graphics APIs the renderer can draw with on this machine. A failure is logged.
   */
  @BoundAction()
  public async refreshRenderBackends(): Promise<void> {
    try {
      const backends: Array<RenderBackendAvailability> = await renderCommands.listBackends();

      this.setRenderBackends(backends);
    } catch (error) {
      this.log.warn("Failed to probe the graphics backends:", error);
    }
  }

  @BoundAction()
  private setRenderBackends(backends: ReadonlyArray<RenderBackendAvailability>): void {
    this.renderBackends = backends;
  }

  @BoundAction()
  public setRenderResolution(resolution: ERenderResolution): void {
    this.log.info("Set render resolution:", resolution);

    this.storedRenderResolution.set(resolution);
  }

  @BoundAction()
  public setRenderOutputScale(scale: number): void {
    const kept: number = clamp(scale, RENDER_OUTPUT_SCALES.min, RENDER_OUTPUT_SCALES.max);

    this.log.info("Set render output scale:", kept);

    this.storedRenderOutputScale.set(kept);
  }

  /**
   * Selects a preset and drops the changes on top of the last one.
   */
  @BoundAction()
  public setRendererPreset(preset: ERenderPreset): void {
    this.log.info("Set renderer preset:", preset);

    this.storeRendererChoice({ overrides: {}, preset });
  }

  /**
   * Merges changes into those on top of the preset.
   */
  @BoundAction()
  public setRendererOverrides(overrides: IRenderFeatureOverrides): void {
    this.storeRendererChoice({
      overrides: mergeRenderFeatureOverrides(this.rendererChoice.overrides, overrides),
      preset: this.rendererChoice.preset,
    });

    const unkept: Array<string> = listUnkeptRenderSettings(overrides, this.rendererChoice.overrides);

    if (unkept.length) {
      this.log.warn("Renderer settings the schema does not take, left to the preset:", unkept);
    }
  }

  private storeRendererChoice(choice: IRenderFeatureChoice): void {
    this.storedRendererChoice.set(toRenderFeatureChoice(choice));
  }
}
