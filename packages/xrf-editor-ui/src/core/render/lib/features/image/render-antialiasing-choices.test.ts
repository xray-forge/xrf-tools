import { describe, expect, it } from "@jest/globals";
import { ERenderAntialiasing } from "@xrf/ipc/types/xrf-renderer-contract";

import { isTemporalAntialiasing } from "@/core/render/lib/features/image/render-antialiasing-choices";

describe("temporal antialiasing", () => {
  it("tells the modes that resolve frames over time, which sharpening applies to at any size", () => {
    expect(Object.values(ERenderAntialiasing).filter(isTemporalAntialiasing)).toEqual([
      ERenderAntialiasing.TAA,
      ERenderAntialiasing.FSR,
      ERenderAntialiasing.DLSS,
    ]);
  });
});
