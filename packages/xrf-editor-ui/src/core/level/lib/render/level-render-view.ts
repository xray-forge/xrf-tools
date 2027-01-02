import { RenderViewOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCamera, WorldCamera } from "@xrf/ipc/types/xrf-world";

import { ILevelCameraOptions } from "@/core/level/lib/camera/level-camera-options";
import { ILevelViewpoint } from "@/core/level/lib/camera/level-viewpoint";
import { ILevelConsoleProfile, ILevelLightScales } from "@/core/level/lib/console-profile/level-console-profile";
import { ILevelFeatureOptions, toLevelRendererFeatures } from "@/core/level/lib/features/level-feature-options";
import { ILevelLodOptions, toLevelRendererLod } from "@/core/level/lib/lod/level-lod-options";
import { ILevelRenderConfig } from "@/core/level/lib/render/level-render-config";
import { ELevelShading, getLevelShading, ILevelShadingChoice } from "@/core/level/lib/view/level-shading";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { ILevelSunShaftsOptions } from "@/core/level/lib/weather/level-sun-shafts-options";
import { toNativeViewOptions } from "@/core/render/lib/native/contract/native-view-options";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { TRenderOutput } from "@/core/render/lib/settings/device/render-resolution";

/**
 * Creates the fly camera of a level view.
 *
 * @param viewpoint - Position and target, in renderer space.
 * @param options - Lens and speeds of the toolbar.
 * @param config - Near and far planes.
 * @returns The camera.
 */
export function toLevelCameraAt(
  viewpoint: ILevelViewpoint,
  options: ILevelCameraOptions,
  config: ILevelRenderConfig
): WorldCamera {
  const { position, target }: ILevelViewpoint = viewpoint;

  return {
    boost: options.boost,
    far: config.cameraFar,
    fieldOfView: options.fieldOfView,
    kind: EWorldCamera.FLY,
    near: config.cameraNear,
    position: [position.x, position.y, position.z],
    sensitivity: options.sensitivity,
    speed: options.speed,
    target: [target.x, target.y, target.z],
  };
}

/**
 * Inputs of a level view's native options.
 */
export interface ILevelViewOptionsInputs {
  /** Toolbar toggles. */
  options: ILevelViewOptions;
  /** Strength of the baked hemisphere occlusion, applied while baked light is on. */
  hemiStrength: number;
  /** Lowest density of the sun shafts, applied while sun shafts are on. */
  sunShafts: ILevelSunShaftsOptions;
  /** Impostor switch distance, applied while impostors are on. */
  lod: ILevelLodOptions;
  /** Overrides of the view, applied while their toggles are on. */
  view: ILevelFeatureOptions;
  /** Features of the settings, which the toolbar can only narrow. */
  features: IRenderFeatureSettings;
  /** Exposure, light scales and image corrections. */
  consoleProfile: ILevelConsoleProfile;
  /** Shading or debug view of the frame. */
  shading: ELevelShading;
  /** Output resolution of the frame. */
  output: TRenderOutput;
}

/**
 * Converts the inputs to the view options of the native viewport.
 */
export function toLevelViewOptions(inputs: ILevelViewOptionsInputs): RenderViewOptions {
  const { options, hemiStrength, sunShafts, lod, view, features, consoleProfile, shading, output } = inputs;
  const { ambient, hemi, sun }: ILevelLightScales = consoleProfile.lightScales;
  const { debugView, surfaceColor }: ILevelShadingChoice = getLevelShading(shading);

  return toNativeViewOptions(
    {
      debugView,
      isNormalMapped: options.isNormalMapped,
      isLit: true,
      isMetered: options.isMetered,
      isWireframe: options.isWireframe,
      skyVisibilityStrength: options.isBaked ? hemiStrength : 0,
      surfaceColor,
    },
    {
      ...toLevelRendererFeatures(features, view, options),
      lod: toLevelRendererLod(features.lod, lod, options.isImpostors),
    },
    { ...options, sunShafts },
    { ...consoleProfile, lightScales: { ambient, skyLight: hemi, sun } },
    output
  );
}
