import { Nullable } from "@xrf/types";

import { IVisualBumpStatus } from "@/core/visuals/lib/visual-bump";
import { EVisualTextureState } from "@/core/visuals/lib/visual-texture";

import { describeTextureState } from "./VisualSubmeshTexture.utils";

/**
 * Describes the upload of a bump pair when either half is not applied.
 *
 * @param status - Status of the pair, or null when the material has none.
 * @returns Text of the row, or null when both halves are applied or there is no pair.
 */
export function describeBumpUpload(status: Nullable<IVisualBumpStatus>): Nullable<string> {
  if (!status || (status.bump === EVisualTextureState.APPLIED && status.companion === EVisualTextureState.APPLIED)) {
    return null;
  }

  const halves: string =
    `bump ${describeTextureState(status.bump).label.toLowerCase()}, ` +
    `bump# ${describeTextureState(status.companion).label.toLowerCase()}`;

  return status.reason ? `${halves}: ${status.reason}` : halves;
}
