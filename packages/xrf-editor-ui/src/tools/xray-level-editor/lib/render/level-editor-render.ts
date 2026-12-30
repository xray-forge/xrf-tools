import {
  ESceneToolKind,
  SceneDrawDescription,
  SceneHelpersDescription,
  SceneObjectId,
} from "@xrf/ipc/types/xrf-editor-levels";
import { Sphere } from "@xrf/ipc/types/xrf-math";
import { RenderHelperOptions, RenderViewOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { VisualBounds } from "@xrf/ipc/types/xrf-visual";
import { WorldToggles } from "@xrf/ipc/types/xrf-world";
import { IPoint3, toPoint3 } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { ILevelSurfaceOptions } from "@/core/level/lib/surface/level-surface-options";
import { IRenderLighting, toNativeAssetLighting } from "@/core/render/lib/lighting/render-lighting";
import { toNativeAssetViewOptions, toNativeWorldToggles } from "@/core/render/lib/native/contract/native-view-options";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { TRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import {
  ILevelEditorHelperOptions,
  isLevelEditorHelperOn,
} from "@/tools/xray-level-editor/lib/helpers/level-editor-helper-options";
import { toSceneRenderModelIds } from "@/tools/xray-level-editor/lib/render/scene-render-id";

/**
 * Neutral noon light used instead of a weather, since a scene has no baked light and the editor shows shape and
 * placement.
 *
 * It is bright for the game's dark albedo. The high sun stands off axis, so walls and floors shade differently, and
 * full ambient keeps unlit rooms readable.
 */
export const DEFAULT_LEVEL_EDITOR_LIGHTING: IRenderLighting = {
  ambientColor: 0xffffff,
  ambientIntensity: 1,
  sunAzimuth: 143,
  sunColor: 0xffffff,
  sunElevation: 60,
  sunIntensity: 1,
};

/**
 * Inputs of a scene's world toggles.
 */
export interface ILevelEditorWorldTogglesInputs {
  /** Hidden scene objects of any tool. */
  hidden: ReadonlyArray<SceneObjectId>;
  /** Helper switches of the Show popover; the spawn points' switch also covers their models. */
  helpers: ILevelEditorHelperOptions;
  /** Whether surfaces the game never draws are shown. */
  isCollisionShown: boolean;
  /** Whether surfaces with the SDK's marker textures are shown. */
  isEditorOnlyShown: boolean;
}

/**
 * Returns the world toggles of a scene, without weather, campfires or sound, and with its hidden objects.
 *
 * A scene reuses the level's object groups: props for scene objects, weapons for collision surfaces, lamps for
 * marker-textured surfaces and items for spawn point models, which follow the spawn points' helper switch.
 */
export function toLevelEditorWorldToggles(inputs: ILevelEditorWorldTogglesInputs): WorldToggles {
  const { hidden, helpers, isCollisionShown, isEditorOnlyShown } = inputs;

  return toNativeWorldToggles(
    {
      isAmbientEffectPlayed: false,
      isCampfireLit: false,
      isRainy: false,
      // A scene marks no artefact as hidden from detectors, and its spawn point models are in the items group.
      isSpawnedDetectorHidden: true,
      isSpawnedItems: helpers.isShown && isLevelEditorHelperOn(helpers, ESceneToolKind.SPAWN),
      isSpawnedLamps: isEditorOnlyShown,
      isSpawnedProps: true,
      isSpawnedReleased: false,
      isSpawnedWeapons: isCollisionShown,
      isThundering: false,
      isWindy: false,
    },
    toSceneRenderModelIds(hidden),
    { isAmbience: false, isHeard: false, isMusic: false, isWorld: false }
  );
}

/**
 * Inputs of a scene's view options.
 */
export interface ILevelEditorViewOptionsInputs {
  surfaces: Pick<ILevelSurfaceOptions, "isNormalMapped" | "isWireframe">;
  /** Render features from the settings, shared by every viewport. */
  features: IRenderFeatureSettings;
  /** Light used instead of a weather. */
  lighting: IRenderLighting;
  /** Render resolution and scale. */
  output: TRenderOutput;
  helpers: RenderHelperOptions;
}

/**
 * Returns the native view options of a scene: textured, under the editor's light, without sky, fog or weather.
 *
 * The backdrop is the level viewer's.
 */
export function toLevelEditorViewOptions(inputs: ILevelEditorViewOptionsInputs): RenderViewOptions {
  const { surfaces, features, lighting, output, helpers } = inputs;
  const view: RenderViewOptions = toNativeAssetViewOptions(
    { isNormalMapped: surfaces.isNormalMapped, isLit: true, isWireframe: surfaces.isWireframe },
    features,
    output
  );

  return { ...view, asset: { ...view.asset, lighting: toNativeAssetLighting(lighting) }, helpers };
}

/**
 * Returns the bounds the camera frames: those of the drawn objects, or of the helpers when none are drawn.
 *
 * @returns The bounds, or null while the drawing is unread or when the scene draws neither.
 */
export function toLevelEditorSceneBounds(
  drawing: Nullable<SceneDrawDescription>,
  helpers: Nullable<SceneHelpersDescription>
): Nullable<VisualBounds> {
  if (!drawing) {
    return null;
  }

  return drawing.bounds ?? helpers?.bounds ?? null;
}

/**
 * Converts a renderer-space sphere for camera framing; a missing radius becomes zero, which frames the centre.
 */
export function toLevelEditorSceneSphere(sphere: Sphere): { center: IPoint3; radius: number } {
  return { center: toPoint3(sphere.center), radius: sphere.radius ?? 0 };
}
