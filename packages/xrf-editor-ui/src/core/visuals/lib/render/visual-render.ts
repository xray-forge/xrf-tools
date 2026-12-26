import {
  ERenderOverlay,
  RenderObjectCapture,
  RenderOverlay,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCamera, WorldCamera } from "@xrf/ipc/types/xrf-world";
import { addVectors, normalise, scaleVector, toRadians, toRawColor, toSphereFitDistance } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { IRenderLighting, toNativeAssetLighting } from "@/core/render/lib/lighting/render-lighting";
import { NATIVE_LINE_WIDTH, toNativeLines } from "@/core/render/lib/native/contract/native-overlay";
import { toNativePictureBackdrop } from "@/core/render/lib/native/contract/native-picture-backdrop";
import { toNativeAssetViewOptions } from "@/core/render/lib/native/contract/native-view-options";
import { toRenderAxesLines, toRenderGridLines } from "@/core/render/lib/scene/render-grid-lines";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { NATIVE_RENDER_OUTPUT, TRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { IVisualPreviewSceneConfig } from "@/core/visuals/lib/scene/scene-config";
import { IVisualPreviewViewOptions } from "@/core/visuals/lib/scene/visual-view-options";
import { IVisualCameraFit } from "@/core/visuals/lib/visual-views";

/**
 * Creates the orbit camera that first frames a model, far enough to fit its sphere.
 *
 * @param fit - Bounding sphere of the model.
 * @param config - Field of view, margin and direction of the camera.
 */
export function toVisualCamera(fit: IVisualCameraFit, config: IVisualPreviewSceneConfig): WorldCamera {
  const { cameraFieldOfView, cameraFitMargin, cameraDirection } = config;
  const distance: number = toSphereFitDistance(fit.radius, toRadians(cameraFieldOfView), cameraFitMargin);

  return {
    far: distance * 100,
    fieldOfView: cameraFieldOfView,
    kind: EWorldCamera.ORBIT,
    near: Math.max(distance / 1000, 0.0001),
    position: addVectors(fit.center, scaleVector(normalise(cameraDirection), distance)),
    target: [...fit.center],
  };
}

/**
 * Creates the view options a native viewport draws the model with.
 *
 * @param options - View toggles of the toolbar.
 * @param lighting - Light set in the toolbar.
 * @param config - Background, checkerboard and mesh colour of the viewer.
 * @param features - Renderer features set for every viewport.
 * @param output - Resolution the frame is resolved at before the viewport.
 */
export function toVisualViewOptions(
  options: IVisualPreviewViewOptions,
  lighting: IRenderLighting,
  config: IVisualPreviewSceneConfig,
  features: IRenderFeatureSettings,
  output: TRenderOutput = NATIVE_RENDER_OUTPUT
): RenderViewOptions {
  const view: RenderViewOptions = toNativeAssetViewOptions(
    { isNormalMapped: options.isNormalMapped, isLit: true, isWireframe: options.isWireframe },
    features,
    output
  );

  return {
    ...view,
    asset: {
      ...view.asset,
      backdrop: toRawColor(config.backgroundColor),
      checker: options.isCheckerVisible ? config.checkerRepeat : 0,
      lighting: toNativeAssetLighting(lighting),
      // Colour of an untextured surface, which is otherwise white.
      plainColor: toRawColor(config.meshColor),
    },
    show: { ...view.show, isAlphaVisible: options.isAlphaVisible },
  };
}

/**
 * Creates the view options that show the model alone as a picture over a backdrop.
 *
 * @param object - Picture of the model to show live.
 * @param backdrop - Backdrop behind the picture.
 * @param view - View options of the model otherwise.
 * @param pixelRatio - Device pixels per CSS pixel.
 */
export function toVisualObjectViewOptions(
  object: RenderObjectCapture,
  backdrop: EPictureBackdrop,
  view: RenderViewOptions,
  pixelRatio: number
): RenderViewOptions {
  return { ...view, asset: { ...view.asset, ...toNativePictureBackdrop(backdrop, pixelRatio), object } };
}

/**
 * Creates the visible overlays of a model: the grid, the axes, the skeleton and the highlighted joint.
 *
 * The joint is drawn only with the skeleton.
 *
 * @param options - View toggles of the toolbar.
 * @param radius - Radius of the model's bounding sphere, which sizes the grid and the axes.
 * @param joint - Position of the highlighted joint, or null for none.
 * @param config - Colours and sizes of the overlays.
 */
export function toVisualOverlays(
  options: Pick<IVisualPreviewViewOptions, "isAxesVisible" | "isGridVisible" | "isSkeletonVisible">,
  radius: number,
  joint: Nullable<[number, number, number]>,
  config: IVisualPreviewSceneConfig
): Array<RenderOverlay> {
  const overlays: Array<RenderOverlay> = [];

  if (options.isGridVisible) {
    overlays.push(
      toNativeLines(
        toRenderGridLines(radius, {
          cells: config.gridCells,
          color: config.gridColor,
          originColor: config.gridOriginColor,
        }),
        true
      )
    );
  }

  if (options.isAxesVisible) {
    overlays.push(toNativeLines(toRenderAxesLines(radius), true));
  }

  if (options.isSkeletonVisible) {
    overlays.push({
      color: toRawColor(config.skeletonColor),
      isDepthTested: false,
      kind: ERenderOverlay.SKELETON,
      width: NATIVE_LINE_WIDTH,
    });

    if (joint) {
      overlays.push({
        color: toRawColor(config.highlightColor),
        isDepthTested: false,
        kind: ERenderOverlay.POINTS,
        positions: [[...joint]],
        size: config.highlightSize,
      });
    }
  }

  return overlays;
}
