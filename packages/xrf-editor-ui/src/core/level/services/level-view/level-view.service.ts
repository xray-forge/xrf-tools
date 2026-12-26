import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { LevelObjectKind } from "@xrf/ipc/types/xrf-level-presentation";
import { Logger } from "@xrf/logging";

import { ILevelCameraOptions, toLevelCameraOptions } from "@/core/level/lib/camera/level-camera-options";
import { ILevelFeatureOptions, toLevelFeatureOptions } from "@/core/level/lib/features/level-feature-options";
import { DEFAULT_LEVEL_LOD_OPTIONS, ILevelLodOptions } from "@/core/level/lib/lod/level-lod-options";
import {
  ILevelHelperKindsChange,
  ILevelHelperOptions,
  toLevelHelperOptions,
} from "@/core/level/lib/objects/level-helper-options";
import { ELevelShading } from "@/core/level/lib/view/level-shading";
import {
  DEFAULT_LEVEL_HEMI_STRENGTH,
  DEFAULT_LEVEL_VIEW_OPTIONS,
  ILevelViewOptions,
} from "@/core/level/lib/view/level-view-options";
import { listUnkeptRenderSettings } from "@/core/render/lib/settings/choice/render-feature-choice";
import {
  jsonCodec,
  LEVEL_CAMERA_STORAGE_KEY,
  LEVEL_FEATURES_STORAGE_KEY,
  LEVEL_HELPERS_STORAGE_KEY,
  StoredValue,
} from "@/core/storage";

/**
 * Service for the view options of a level.
 *
 * It binds no keys. Each tool binds its own, so another tool that provides this service gets none of them.
 */
@Injectable()
export class LevelViewService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Toolbar toggles. */
  @RefObservable()
  public options: ILevelViewOptions = DEFAULT_LEVEL_VIEW_OPTIONS;

  /** Strength of the baked hemisphere occlusion, from 0 for none to 1 for full. */
  @RefObservable()
  public hemiStrength: number = DEFAULT_LEVEL_HEMI_STRENGTH;

  /** Distance at which trees switch to impostors. */
  @RefObservable()
  public lod: ILevelLodOptions = DEFAULT_LEVEL_LOD_OPTIONS;

  /** Shading or render target that the viewport shows. */
  @RefObservable()
  public shading: ELevelShading = ELevelShading.FINAL;

  private readonly storedCameraOptions: StoredValue<ILevelCameraOptions> = new StoredValue(
    LEVEL_CAMERA_STORAGE_KEY,
    jsonCodec(toLevelCameraOptions)
  );

  private readonly storedFeatures: StoredValue<ILevelFeatureOptions> = new StoredValue(
    LEVEL_FEATURES_STORAGE_KEY,
    jsonCodec(LevelViewService.readFeatures)
  );

  private readonly storedHelpers: StoredValue<ILevelHelperOptions> = new StoredValue(
    LEVEL_HELPERS_STORAGE_KEY,
    jsonCodec(toLevelHelperOptions)
  );

  /**
   * Stored camera options.
   */
  @Computed()
  public get cameraOptions(): ILevelCameraOptions {
    return this.storedCameraOptions.value;
  }

  /**
   * Stored helper options.
   */
  @Computed()
  public get helpers(): ILevelHelperOptions {
    return this.storedHelpers.value;
  }

  /**
   * Replaces every helper option, as a restored view snapshot does.
   */
  @BoundAction()
  public setHelpers(helpers: ILevelHelperOptions): void {
    this.storedHelpers.set(helpers);
  }

  /**
   * Switches all helpers on or off, keeping the choice of each kind.
   */
  @BoundAction()
  public toggleHelpers(): void {
    this.storedHelpers.set({ ...this.helpers, isShown: !this.helpers.isShown });
  }

  /**
   * Changes the look of the helpers without their switches.
   */
  @BoundAction()
  public setHelperLook(
    helpers: Partial<
      Pick<ILevelHelperOptions, "distanceScale" | "isRestFaded" | "isScreenshotHelped" | "occludedStrength">
    >
  ): void {
    this.storedHelpers.set({ ...this.helpers, ...helpers });
  }

  /**
   * Switches the spheres of sound emitters, which draw only while helpers are shown.
   */
  @BoundAction()
  public toggleSoundEmitters(): void {
    this.storedHelpers.set({ ...this.helpers, isEmitterShown: !this.helpers.isEmitterShown });
  }

  /**
   * Switches the helpers of several kinds, which draw only while helpers are shown.
   */
  @BoundAction()
  public setHelperKinds(change: ILevelHelperKindsChange): void {
    const { kinds, isOn } = change;

    this.storedHelpers.set({
      ...this.helpers,
      kinds: { ...this.helpers.kinds, ...Object.fromEntries(kinds.map((kind: LevelObjectKind) => [kind, isOn])) },
    });
  }

  /**
   * Stored overrides of the renderer's features; unset values follow the settings.
   */
  @Computed()
  public get features(): ILevelFeatureOptions {
    return this.storedFeatures.value;
  }

  @BoundAction()
  public setOptions(options: ILevelViewOptions): void {
    this.options = options;
  }

  /**
   * Sets one toolbar toggle.
   */
  @BoundAction()
  public setOption(option: keyof ILevelViewOptions, isOn: boolean): void {
    this.options = { ...this.options, [option]: isOn };
  }

  /**
   * Flips one toolbar toggle.
   */
  @BoundAction()
  public toggleOption(option: keyof ILevelViewOptions): void {
    this.setOption(option, !this.options[option]);
  }

  @BoundAction()
  public setHemiStrength(hemiStrength: number): void {
    this.hemiStrength = hemiStrength;
  }

  @BoundAction()
  public setCameraOptions(cameraOptions: ILevelCameraOptions): void {
    this.storedCameraOptions.set(cameraOptions);
  }

  @BoundAction()
  public setShading(shading: ELevelShading): void {
    this.shading = shading;
  }

  @BoundAction()
  public setLod(lod: ILevelLodOptions): void {
    this.lod = lod;
  }

  /**
   * Stores the view's feature overrides, dropping values the schema does not accept with a warning.
   */
  @BoundAction()
  public setFeatures(features: ILevelFeatureOptions): void {
    const kept: ILevelFeatureOptions = toLevelFeatureOptions(features);
    const unkept: Array<string> = listUnkeptRenderSettings(features, kept);

    if (unkept.length) {
      this.log.warn("View features the schema does not take, left to the settings:", unkept);
    }

    this.storedFeatures.set(kept);
  }

  /**
   * Clears the view's overrides of some features and keeps the others.
   *
   * @param keys - Features that follow the settings again.
   */
  @BoundAction()
  public resetFeatures(keys: ReadonlyArray<keyof ILevelFeatureOptions>): void {
    const unset: ILevelFeatureOptions = toLevelFeatureOptions(null);

    this.setFeatures({
      ...this.features,
      ...Object.fromEntries(keys.map((key: keyof ILevelFeatureOptions) => [key, unset[key]])),
    });
  }

  /**
   * Reads stored feature overrides, dropping values the schema does not accept with a warning.
   *
   * @param stored - Parsed stored value, or null when nothing was stored.
   */
  private static readFeatures(stored: unknown): ILevelFeatureOptions {
    const features: ILevelFeatureOptions = toLevelFeatureOptions(stored);
    const unkept: Array<string> = listUnkeptRenderSettings(stored, features);

    if (unkept.length) {
      Logger.warn("Stored view features the schema does not take, left to the settings:", unkept);
    }

    return features;
  }

  /**
   * Resets the toggles, hemisphere strength, impostor distance and shading; the stored options stay.
   */
  @OnDeactivation()
  @BoundAction()
  public clear(): void {
    this.options = DEFAULT_LEVEL_VIEW_OPTIONS;
    this.hemiStrength = DEFAULT_LEVEL_HEMI_STRENGTH;
    this.lod = DEFAULT_LEVEL_LOD_OPTIONS;
    this.shading = ELevelShading.FINAL;
  }
}
