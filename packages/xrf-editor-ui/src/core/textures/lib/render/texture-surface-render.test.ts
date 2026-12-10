import { describe, expect, it } from "@jest/globals";
import { ETextureSurfaceAlpha, ETextureSurfaceShape } from "@xrf/ipc/types/xrf-editor-textures";
import { RenderViewOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { VIEWPORT } from "@xrf/ui/theme";

import { mockRenderFeatures } from "@/core/render/fixtures/render.mocks";
import { MOCK_TEXTURE, mockTextureDescription } from "@/core/textures/fixtures/texture.mocks";
import { toTexturesShowRequest, toTextureViewOptions } from "@/core/textures/lib/render/texture-surface-render";
import { DEFAULT_TEXTURE_LIGHTING } from "@/core/textures/lib/texture-lighting";
import { ITextureSurfaceOptions } from "@/core/textures/lib/texture-surface";

const OPTIONS: ITextureSurfaceOptions = {
  alpha: ETextureSurfaceAlpha.BLENDED,
  isNormalMapped: false,
  isLit: false,
  shape: ETextureSurfaceShape.CUBE,
  tiling: 3,
};

describe("toTexturesShowRequest", () => {
  it("asks for the texture as its description named it, on the body and with the alpha the view asks", () => {
    const description = mockTextureDescription(MOCK_TEXTURE, {
      base: { shape: { format: "DXT1", height: 512, mipmapLevels: 1, width: 1024 }, size: 1 },
    });

    expect(toTexturesShowRequest(description, OPTIONS)).toEqual({
      alpha: ETextureSurfaceAlpha.BLENDED,
      aspect: 2,
      roots: description.roots,
      shape: ETextureSurfaceShape.CUBE,
      source: description.source,
      tiling: 3,
    });
  });

  it("asks for nothing while no texture is open", () => {
    expect(toTexturesShowRequest(null, OPTIONS)).toBeNull();
  });
});

describe("toTextureViewOptions", () => {
  it("carries the lit and bump switches, against the alpha checkerboard at the device's pixel size", () => {
    const options: RenderViewOptions = toTextureViewOptions(OPTIONS, DEFAULT_TEXTURE_LIGHTING, mockRenderFeatures(), 2);

    expect(options.mode.isLit).toBe(false);
    expect(options.mode.isNormalMapped).toBe(false);
    expect(options.asset.backdropCheckerboard?.size).toBe(VIEWPORT.checkerboardSquare * 2);
    expect(options.show.isSkyVisible).toBe(false);
    expect(options.features.exposure.isEnabled).toBe(false);
  });
});
