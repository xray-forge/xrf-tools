import { describe, expect, it } from "@jest/globals";

import { decodeXrayBumpTexel, IMaterialBumpTexel } from "@/core/materials/lib/material-bump-texel";

describe("decodeXrayBumpTexel", () => {
  it("reconstructs the normal, gloss and height of a synthesized texel pair as sload.h does", () => {
    // Nu.wzy is (1.0, 0.5, 0.5) and the companion's error term is (-0.5, -0.5, 0.0). Height is the companion's alpha;
    // its blue channel is the error of the normal's z.
    const decoded: IMaterialBumpTexel = decodeXrayBumpTexel([0.6, 0.5, 0.5, 1.0], [0.5, 0.5, 1.0, 0.25]);

    expect(decoded.normal[0]).toBeCloseTo(0.5);
    expect(decoded.normal[1]).toBeCloseTo(0.0);
    expect(decoded.normal[2]).toBeCloseTo(0.5);
    expect(decoded.gloss).toBeCloseTo(0.36);
    expect(decoded.height).toBeCloseTo(0.25);
  });

  it("decodes the flat dummy pair to a normal pointing straight out", () => {
    // Pair the engine draws for a missing bump: no tilt and no gloss.
    const decoded: IMaterialBumpTexel = decodeXrayBumpTexel([0.0, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, 0.5]);

    expect(decoded.normal).toEqual([0, 0, 0]);
    expect(decoded.gloss).toBe(0);
  });
});
