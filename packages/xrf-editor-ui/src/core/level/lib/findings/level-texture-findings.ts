import { ERenderTextureGroup } from "@xrf/ipc/types/xrf-renderer-contract";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelTextureFindingRule } from "@/core/level/lib/findings/level-texture-finding-rule";
import { ILevelTextureFinding } from "@/core/level/lib/texture/level-texture-report";

/**
 * Converts texture problems to finding rows, with the grass textures under their own rule.
 *
 * @param textures - Texture references with problems, with their reasons.
 * @returns The rows, in the same order.
 */
export function listTextureFindings(textures: ReadonlyArray<ILevelTextureFinding>): Array<IEditorFinding> {
  return textures.map((finding: ILevelTextureFinding) => ({
    message: finding.reason,
    rule:
      finding.group === ERenderTextureGroup.GRASS
        ? ELevelTextureFindingRule.GRASS_TEXTURE
        : ELevelTextureFindingRule.TEXTURE,
    subject: finding.reference,
  }));
}
