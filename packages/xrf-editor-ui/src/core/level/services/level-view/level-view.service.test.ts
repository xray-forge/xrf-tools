import { beforeEach, describe, expect, it } from "@jest/globals";
import { ERenderAntialiasing } from "@xrf/ipc/types/xrf-renderer-contract";

import { mockLevelFeatureOptions } from "@/core/level/fixtures/level.mocks";
import { DEFAULT_LEVEL_CAMERA_OPTIONS, ILevelCameraOptions } from "@/core/level/lib/camera/level-camera-options";
import {
  DEFAULT_LEVEL_HEMI_STRENGTH,
  DEFAULT_LEVEL_VIEW_OPTIONS,
  ILevelViewOptions,
} from "@/core/level/lib/view/level-view-options";
import { LevelViewService } from "@/core/level/services/level-view/level-view.service";
import { clearLocalStorage, setLocalStorageValue } from "@/core/storage";
import { mockInjectedService } from "@/fixtures/utils/container";

describe("LevelViewService", () => {
  beforeEach(() => {
    clearLocalStorage();
  });

  it("starts with the defaults", () => {
    const { service } = mockInjectedService(LevelViewService);

    expect(service.options).toEqual(DEFAULT_LEVEL_VIEW_OPTIONS);
    expect(service.hemiStrength).toBe(DEFAULT_LEVEL_HEMI_STRENGTH);
    expect(service.cameraOptions).toEqual(DEFAULT_LEVEL_CAMERA_OPTIONS);
  });

  it("takes what the viewer switched on", () => {
    const { service } = mockInjectedService(LevelViewService);

    service.setOptions({ ...DEFAULT_LEVEL_VIEW_OPTIONS, isGridVisible: !DEFAULT_LEVEL_VIEW_OPTIONS.isGridVisible });
    service.setHemiStrength(0.5);
    service.setCameraOptions({ ...DEFAULT_LEVEL_CAMERA_OPTIONS, fieldOfView: 40 });

    expect(service.options.isGridVisible).toBe(!DEFAULT_LEVEL_VIEW_OPTIONS.isGridVisible);
    expect(service.hemiStrength).toBe(0.5);
    expect(service.cameraOptions.fieldOfView).toBe(40);
  });

  // The renderer may be on a thread of its own, and a value posted to it is structured-cloned. A deep observable
  // is a proxy, which cannot be cloned at all: holding these by reference is what lets the view cross the thread.
  it("holds what it was given rather than a copy that could not cross a thread", () => {
    const { service } = mockInjectedService(LevelViewService);

    const options: ILevelViewOptions = { ...DEFAULT_LEVEL_VIEW_OPTIONS };
    const camera: ILevelCameraOptions = { ...DEFAULT_LEVEL_CAMERA_OPTIONS };

    service.setOptions(options);
    service.setCameraOptions(camera);

    expect(service.options).toBe(options);
    expect(service.cameraOptions).toBe(camera);

    expect(() => structuredClone({ cameraOptions: service.cameraOptions, options: service.options })).not.toThrow();
  });

  it("forgets the last level's toggles and keeps the camera and the features", () => {
    const { service } = mockInjectedService(LevelViewService);
    const camera: ILevelCameraOptions = { ...DEFAULT_LEVEL_CAMERA_OPTIONS, fieldOfView: 40 };

    service.setOptions({ ...DEFAULT_LEVEL_VIEW_OPTIONS, isGridVisible: !DEFAULT_LEVEL_VIEW_OPTIONS.isGridVisible });
    service.setCameraOptions(camera);
    service.setFeatures({ ...mockLevelFeatureOptions(), shadows: { filter: 0 } });
    service.clear();

    expect(service.options).toEqual(DEFAULT_LEVEL_VIEW_OPTIONS);
    expect(service.cameraOptions).toEqual(camera);
    expect(service.features.shadows).toEqual({ filter: 0 });
  });

  it("starts from the camera and the features the last run stored", () => {
    const first = mockInjectedService(LevelViewService).service;

    first.setCameraOptions({ ...DEFAULT_LEVEL_CAMERA_OPTIONS, speed: 30 });
    first.setFeatures({ ...mockLevelFeatureOptions(), antialiasing: ERenderAntialiasing.TAA });

    const { service } = mockInjectedService(LevelViewService);

    expect(service.cameraOptions.speed).toBe(30);
    expect(service.features.antialiasing).toBe(ERenderAntialiasing.TAA);
  });

  it("drops a feature the schema does not take as it is set, as it would be once read back", () => {
    const { service } = mockInjectedService(LevelViewService);
    const reflections: object = { quality: "medium", steps: 48 };

    service.setFeatures({ ...mockLevelFeatureOptions(), reflections });

    expect(service.features.reflections).toEqual({ steps: 48 });
  });

  // A popover's reset gives back what it sets alone: a value the view set from another popover stays.
  it("leaves the features asked to the settings again, and the rest as the view set them", () => {
    const { service } = mockInjectedService(LevelViewService);

    service.setFeatures({
      ...mockLevelFeatureOptions(),
      antialiasing: ERenderAntialiasing.TAA,
      output: { scale: 0.75 },
      upscaling: { sharpening: 0.4 },
      reflections: { steps: 48 },
    });
    service.resetFeatures(["antialiasing", "upscaling", "output"]);

    expect(service.features).toEqual({ ...mockLevelFeatureOptions(), reflections: { steps: 48 } });
  });

  it("starts from the defaults where what was stored does not read", () => {
    setLocalStorageValue("xrf.preference.level-camera", "{not json");
    setLocalStorageValue("xrf.preference.level-features", JSON.stringify({ antialiasing: "none", grass: 4 }));

    const { service } = mockInjectedService(LevelViewService);

    expect(service.cameraOptions).toEqual(DEFAULT_LEVEL_CAMERA_OPTIONS);
    expect(service.features).toEqual(mockLevelFeatureOptions());
  });
});
