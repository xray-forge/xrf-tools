import { TMaterialTexel } from "./material-texel";

/**
 * Values the engine reconstructs from one texel of a bump pair, as `sload.h` does.
 */
export interface IMaterialBumpTexel {
  normal: [number, number, number];
  gloss: number;
  height: number;
}

/**
 * Reconstructs the normal, gloss and height from one texel of a bump pair, as the engine does.
 *
 * `Nu.wzy` is the bump's (alpha, blue, green) and the companion's rgb is its quantisation error, so the normal is
 * `Nu.wzy + (NuE.xyz - 1.0)`. It is not normalised: the shader does that after rotating it through the tangent basis.
 *
 * Height is the companion's alpha, which the generator writes and parallax samples. The `NuE.z` that `surface_bumped`
 * assigns is the error of the normal's z.
 *
 * @param nu - Texel of the bump, `normal.gloss`.
 * @param nuE - Texel of the companion, `normal_error.height`.
 * @returns Tangent-space normal, gloss and height.
 */
export function decodeXrayBumpTexel(nu: TMaterialTexel, nuE: TMaterialTexel): IMaterialBumpTexel {
  return {
    normal: [nu[3] + (nuE[0] - 1), nu[2] + (nuE[1] - 1), nu[1] + (nuE[2] - 1)],
    gloss: nu[0] * nu[0],
    height: nuE[3],
  };
}
