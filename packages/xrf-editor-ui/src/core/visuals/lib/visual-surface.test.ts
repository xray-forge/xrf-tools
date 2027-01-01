import { describe, expect, it } from "@jest/globals";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { VisualSubmesh } from "@xrf/ipc/types/xrf-visual";

import { ERenderDraw } from "@/core/render/lib/surface/render-draw";
import { IRenderSurfaceDraw, OPAQUE_RENDER_SURFACE_DRAW } from "@/core/render/lib/surface/render-surface-draw";
import {
  mockAlphaSurfaceDescriptor,
  mockPackedSubmesh,
  mockSurfaceDescriptor,
} from "@/core/visuals/fixtures/visual.mocks";
import { createVisualSurfaces } from "@/core/visuals/lib/visual-surface";

describe("createVisualSurfaces", () => {
  it("joins each submesh on its own position, which is what the backend answered in", () => {
    const submeshes: Array<VisualSubmesh> = [
      mockPackedSubmesh({ index: 0, shaderName: "models\\model" }),
      mockPackedSubmesh({ index: 1, shaderName: "models\\model_aref" }),
      mockPackedSubmesh({ index: 2, shaderName: null }),
      mockPackedSubmesh({ index: 3, shaderName: "models\\never_answered" }),
    ];
    const surfaces: Array<XraySurfaceDescriptor> = [mockSurfaceDescriptor(), mockAlphaSurfaceDescriptor()];

    const states: Map<number, IRenderSurfaceDraw> = createVisualSurfaces(submeshes, surfaces);

    expect(states.get(0)).toEqual(OPAQUE_RENDER_SURFACE_DRAW);
    expect(states.get(1)!.draw).toBe(ERenderDraw.CUT_OUT);
    // A submesh without a shader, or with an unknown one, is drawn opaque.
    expect(states.get(2)).toEqual(OPAQUE_RENDER_SURFACE_DRAW);
    expect(states.get(3)).toEqual(OPAQUE_RENDER_SURFACE_DRAW);
  });

  it("answers for every submesh of a model opened before surfaces existed", () => {
    const states: Map<number, IRenderSurfaceDraw> = createVisualSurfaces([mockPackedSubmesh({ index: 7 })]);

    expect(states.get(7)).toEqual(OPAQUE_RENDER_SURFACE_DRAW);
  });
});
