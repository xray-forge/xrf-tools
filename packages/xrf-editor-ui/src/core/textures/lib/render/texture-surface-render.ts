import { texturesCommands } from "@xrf/ipc/commands/textures";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { RenderViewOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCamera, WorldCamera } from "@xrf/ipc/types/xrf-world";
import { parseHexColor, toRawColor } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { VIEWPORT } from "@xrf/ui/theme";

import { IRenderLighting, toNativeAssetLighting } from "@/core/render/lib/lighting/render-lighting";
import { toNativePictureBackdrop } from "@/core/render/lib/native/contract/native-picture-backdrop";
import { toNativeAssetViewOptions } from "@/core/render/lib/native/contract/native-view-options";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { NATIVE_RENDER_OUTPUT, TRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { ITextureSurfaceOptions, toTextureAspect } from "@/core/textures/lib/texture-surface";

/**
 * Request for the renderer to draw a texture on a body, or null for none.
 */
export type TTexturesShowRequest = Parameters<typeof texturesCommands.showTexture>[1];

/**
 * Camera the body is first seen from, and reset to.
 */
export const TEXTURE_SURFACE_CAMERA: WorldCamera = {
  far: 100,
  fieldOfView: 45,
  kind: EWorldCamera.ORBIT,
  near: 0.01,
  position: [0, 0, 5],
  target: [0, 0, 0],
};

/**
 * Builds the renderer's request for the texture on screen.
 *
 * @param description - Texture on screen, or null for none.
 * @param options - Options of the lit surface.
 * @returns The request, or null without a texture.
 */
export function toTexturesShowRequest(
  description: Nullable<TextureDescription>,
  options: ITextureSurfaceOptions
): TTexturesShowRequest {
  return description
    ? {
        alpha: options.alpha,
        aspect: toTextureAspect(description),
        roots: description.roots,
        shape: options.shape,
        source: description.source,
        tiling: options.tiling,
      }
    : null;
}

/**
 * Builds the view options of the native viewport, with the alpha checkerboard behind the body.
 *
 * @param options - Options of the lit surface.
 * @param lighting - Light the body is shaded by.
 * @param features - Renderer features set for every viewport.
 * @param pixelRatio - Device pixels per CSS pixel, which sizes the checkerboard's squares.
 * @param output - Resolution the frame is rendered at before it is scaled to the viewport.
 * @returns The view options.
 */
export function toTextureViewOptions(
  options: ITextureSurfaceOptions,
  lighting: IRenderLighting,
  features: IRenderFeatureSettings,
  pixelRatio: number,
  output: TRenderOutput = NATIVE_RENDER_OUTPUT
): RenderViewOptions {
  const view: RenderViewOptions = toNativeAssetViewOptions(
    { isNormalMapped: options.isNormalMapped, isLit: options.isLit, isWireframe: false },
    features,
    output
  );

  return {
    ...view,
    asset: {
      ...view.asset,
      ...toNativePictureBackdrop(EPictureBackdrop.CHECKERBOARD, pixelRatio),
      lighting: toNativeAssetLighting(lighting),
      plainColor: toRawColor(parseHexColor(VIEWPORT.slabEdge)),
    },
  };
}
