import { ERenderTextureGroup } from "@xrf/ipc/types/xrf-renderer-contract";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelTextureFindingRule } from "@/core/level/lib/findings/level-texture-finding-rule";
import { ILevelTextureFinding } from "@/core/level/lib/texture/level-texture-report";

/**
 * What the texture set has to say, as rows, the grass's apart from the surfaces'.
 *
 * @param textures - Every reference it could not answer for properly, with its reason.
 * @returns The rows, in the order the set read them.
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
